//! Optional GPU execution of the compositor's shared scene. No alternate layout.
use super::*;
use smithay::backend::{
    allocator::{
        Buffer, Modifier,
        dmabuf::{AsDmabuf, Dmabuf},
        gbm::{GbmBuffer, GbmBufferFlags, GbmDevice},
    },
    egl::{EGLContext, EGLDisplay},
    renderer::{ExportMem, element::texture::TextureRenderElement, gles::GlesRenderer},
};

type DesktopResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;
smithay::backend::renderer::element::render_elements! {
    pub(super) WorkspaceElement<R> where R: ImportMem;
    Memory=MemoryRenderBufferRenderElement<R>,
    Texture=TextureRenderElement<R::TextureId>,
}
pub(super) trait DesktopBackend: Renderer + ImportAll + ImportMem {
    fn workspace_element(
        &mut self,
        buffers: &WorkspaceBuffers,
        view: &WorkspaceView,
        scale: f64,
    ) -> std::result::Result<WorkspaceElement<Self>, Self::Error>
    where
        Self: Sized;
}
impl DesktopBackend for PixmanRenderer {
    fn workspace_element(
        &mut self,
        b: &WorkspaceBuffers,
        v: &WorkspaceView,
        scale: f64,
    ) -> std::result::Result<WorkspaceElement<Self>, Self::Error> {
        Ok(MemoryRenderBufferRenderElement::from_buffer(
            self,
            v.rect.loc.to_f64().to_physical(scale),
            &b.framebuffer,
            Some(v.alpha),
            Some(workspace_view_source(v, scale)),
            Some(v.rect.size),
            Kind::Unspecified,
        )?
        .into())
    }
}
impl DesktopBackend for GlesRenderer {
    fn workspace_element(
        &mut self,
        b: &WorkspaceBuffers,
        v: &WorkspaceView,
        scale: f64,
    ) -> std::result::Result<WorkspaceElement<Self>, Self::Error> {
        if let Some(texture) = b.gpu.as_ref() {
            Ok(TextureRenderElement::from_texture_render_buffer(
                v.rect.loc.to_f64().to_physical(scale),
                texture,
                Some(v.alpha),
                Some(workspace_view_source(v, scale)),
                Some(v.rect.size),
                Kind::Unspecified,
            )
            .into())
        } else {
            Ok(MemoryRenderBufferRenderElement::from_buffer(
                self,
                v.rect.loc.to_f64().to_physical(scale),
                &b.framebuffer,
                Some(v.alpha),
                Some(workspace_view_source(v, scale)),
                Some(v.rect.size),
                Kind::Unspecified,
            )?
            .into())
        }
    }
}

// Keep allocation, EGL import and KMS registration in agreement about layout.
// In particular, NVIDIA exposes tiled render targets, not implicit/linear ones.
fn allocate_scanout<A: std::os::fd::AsFd + 'static>(
    gbm: &GbmDevice<A>,
    display: &EGLDisplay,
    size: Size<i32, Physical>,
) -> io::Result<GbmBuffer> {
    let modifiers = display
        .dmabuf_render_formats()
        .iter()
        .filter(|f| f.code == Fourcc::Xrgb8888 && f.modifier != Modifier::Invalid)
        .map(|f| f.modifier)
        .collect::<Vec<_>>();
    let flags = GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT;
    if modifiers.is_empty() {
        return gbm
            .create_buffer_object::<()>(size.w as u32, size.h as u32, Fourcc::Xrgb8888, flags)
            .map(|bo| GbmBuffer::from_bo(bo, true));
    }
    gbm.create_buffer_object_with_modifiers2::<()>(
        size.w as u32,
        size.h as u32,
        Fourcc::Xrgb8888,
        modifiers.into_iter(),
        flags,
    )
    .map(|bo| GbmBuffer::from_bo(bo, false))
}
fn framebuffer_flags(buffer: &GbmBuffer) -> control::FbCmd2Flags {
    if Buffer::format(buffer).modifier == Modifier::Invalid {
        control::FbCmd2Flags::empty()
    } else {
        control::FbCmd2Flags::MODIFIERS
    }
}

pub(super) struct Scanout {
    pub framebuffer: control::framebuffer::Handle,
    pub dmabuf: Dmabuf,
    _buffer: GbmBuffer,
    device: DrmDeviceFd,
}
impl Drop for Scanout {
    fn drop(&mut self) {
        let _ = self.device.destroy_framebuffer(self.framebuffer);
    }
}
pub(super) struct DesktopGpu {
    pub renderer: GlesRenderer,
    pub scanouts: [Scanout; 2],
}
impl DesktopGpu {
    pub fn new(device: &drm::DrmDevice, size: Size<i32, Physical>) -> DesktopResult<Self> {
        // Use the display's exact device, never an unrelated first GPU.
        let gbm = GbmDevice::new(device.device_fd().clone())?;
        let display = unsafe { EGLDisplay::new(gbm.clone())? };
        let context = EGLContext::new(&display)?;
        let mut renderer = unsafe { GlesRenderer::new(context)? };
        let name = renderer.with_context(|gl| unsafe {
            let p = gl.GetString(smithay::backend::renderer::gles::ffi::RENDERER);
            if p.is_null() {
                String::new()
            } else {
                std::ffi::CStr::from_ptr(p.cast())
                    .to_string_lossy()
                    .into_owned()
            }
        })?;
        if name.is_empty()
            || ["llvmpipe", "softpipe", "software", "swrast"]
                .iter()
                .any(|s| name.to_lowercase().contains(s))
        {
            return Err(io::Error::other("no hardware GL renderer on display device").into());
        }
        tracing::info!(renderer = %name, "desktop GPU selected");
        let make = |renderer: &mut GlesRenderer| -> DesktopResult<Scanout> {
            let buffer = allocate_scanout(&gbm, &display, size)?;
            let mut dmabuf = buffer.export()?;
            // Validate import/render before selecting this backend.
            let mut target = renderer.bind(&mut dmabuf)?;
            let mut frame = renderer.render(&mut target, size, Transform::Normal)?;
            frame.clear(
                Color32F::new(0.027, 0.075, 0.082, 1.0),
                &[Rectangle::from_size(size)],
            )?;
            frame.finish()?.wait()?;
            drop(target);
            let framebuffer = device.add_planar_framebuffer(&buffer, framebuffer_flags(&buffer))?;
            Ok(Scanout {
                framebuffer,
                dmabuf,
                _buffer: buffer,
                device: device.device_fd().clone(),
            })
        };
        let scanouts = [make(&mut renderer)?, make(&mut renderer)?];
        tracing::info!("GPU desktop composition enabled on display device");
        Ok(Self { renderer, scanouts })
    }
    pub fn capture(
        &mut self,
        front: usize,
        size: Size<i32, Physical>,
    ) -> DesktopResult<hardware_keys::Capture> {
        let mut dmabuf = self.scanouts[front].dmabuf.clone();
        let target = self.renderer.bind(&mut dmabuf)?;
        let mapping = self.renderer.copy_framebuffer(
            &target,
            Rectangle::from_size((size.w, size.h).into()),
            Fourcc::Argb8888,
        )?;
        // Smithay's Normal projection renders buffer row zero at GL row zero.
        // ReadPixels already matches our top-to-bottom CPU buffer convention.
        let pixels = self.renderer.map_texture(&mapping)?.to_vec();
        let stride = size.w as usize * 4;
        Ok(hardware_keys::Capture {
            pixels,
            width: size.w,
            height: size.h,
            stride: stride as i32,
        })
    }

    /// Reads parts of a finished frame into a buffer laid out like the output.
    pub fn read_region(
        &mut self,
        front: usize,
        rects: &[Rectangle<i32, Physical>],
        out: &mut [u8],
        stride: usize,
    ) -> DesktopResult<()> {
        let mut dmabuf = self.scanouts[front].dmabuf.clone();
        let target = self.renderer.bind(&mut dmabuf)?;
        for rect in rects {
            let region = Rectangle::new(
                (rect.loc.x, rect.loc.y).into(),
                (rect.size.w, rect.size.h).into(),
            );
            let mapping = self
                .renderer
                .copy_framebuffer(&target, region, Fourcc::Argb8888)?;
            let pixels = self.renderer.map_texture(&mapping)?;
            let row = rect.size.w as usize * 4;
            let start = rect.loc.y as usize * stride + rect.loc.x as usize * 4;
            for (y, line) in pixels.chunks_exact(row).enumerate() {
                out[start + y * stride..][..row].copy_from_slice(line);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smithay::backend::egl::EGLDevice;
    use smithay::backend::renderer::element::Element;

    #[test]
    fn fractional_scale_changes_geometry_not_opacity() {
        let palette = outpost_tokens::workspace_palette(
            Default::default(),
            Default::default(),
            outpost_tokens::Appearance::Dark,
            None,
        );
        let rect = CoreRect::new(30, 40, 200, 100);
        for scale in [1.0, 1.25, 1.5, 2.0, 2.5] {
            for element in snap_preview_border_elements(rect, scale, palette) {
                assert_eq!(element.color().components(), palette.focus.as_srgba_f32());
            }
            let element = solid_color_rect_element(rect, scale, [0.1, 0.2, 0.3, 0.5]);
            assert_eq!(element.color().a(), 0.5);
            assert_eq!(
                element.geometry(scale.into()),
                smithay_rect(rect).to_physical_precise_round(scale)
            );
        }
    }

    #[test]
    #[ignore = "explicit DRM primary node required; allocation/render/readback only, no modesetting"]
    fn scanout_buffers_render_and_read_back() {
        use std::os::fd::{AsFd, BorrowedFd};
        struct ProbeDevice(std::fs::File);
        impl AsFd for ProbeDevice {
            fn as_fd(&self) -> BorrowedFd<'_> {
                self.0.as_fd()
            }
        }
        impl smithay::reexports::drm::Device for ProbeDevice {}
        impl control::Device for ProbeDevice {}
        let path = std::env::var("OUTPOST_DRM_PRIMARY_NODE").expect("explicit primary node");
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .unwrap();
        let device = std::sync::Arc::new(ProbeDevice(file));
        let gbm = GbmDevice::new(device.clone()).unwrap();
        let display = unsafe { EGLDisplay::new(gbm.clone()).unwrap() };
        let context = EGLContext::new(&display).unwrap();
        let mut renderer = unsafe { GlesRenderer::new(context).unwrap() };
        for size in [(800, 500), (2880, 1800), (3840, 2160)] {
            let size: Size<i32, Physical> = size.into();
            let buffer = allocate_scanout(&gbm, &display, size).unwrap();
            eprintln!("{size:?}: {:?}", Buffer::format(&buffer));
            let mut dmabuf = buffer.export().unwrap();
            let mut target = renderer.bind(&mut dmabuf).unwrap();
            let mut frame = renderer
                .render(&mut target, size, Transform::Normal)
                .unwrap();
            frame
                .clear(Color32F::BLACK, &[Rectangle::from_size(size)])
                .unwrap();
            frame
                .clear(
                    Color32F::new(1.0, 0.0, 0.0, 1.0),
                    &[Rectangle::new((0, 0).into(), (20, 20).into())],
                )
                .unwrap();
            frame.finish().unwrap().wait().unwrap();
            let mapping = renderer
                .copy_framebuffer(
                    &target,
                    Rectangle::from_size((size.w, size.h).into()),
                    Fourcc::Argb8888,
                )
                .unwrap();
            let bytes = renderer.map_texture(&mapping).unwrap();
            assert_eq!(&bytes[..3], &[0, 0, 255]);
            let bottom = ((size.h - 1) * size.w * 4) as usize;
            assert_eq!(&bytes[bottom..bottom + 3], &[0, 0, 0]);
            // Register only our private buffer; never set_crtc/page_flip/set_master.
            let fb = device
                .add_planar_framebuffer(&buffer, framebuffer_flags(&buffer))
                .unwrap();
            device.destroy_framebuffer(fb).unwrap();
            eprintln!("render, upright readback and KMS registration passed");
        }
    }

    fn test_renderer() -> GlesRenderer {
        for device in EGLDevice::enumerate().unwrap() {
            if let Ok(display) = unsafe { EGLDisplay::new(device) }
                && let Ok(context) = EGLContext::new(&display)
                && let Ok(renderer) = unsafe { GlesRenderer::new(context) }
            {
                return renderer;
            }
        }
        panic!("EGL device required for explicit GPU parity test");
    }
    #[test]
    #[ignore = "offscreen EGL upload performance evidence"]
    fn screensaver_upload_benchmark() {
        let mut gpu = test_renderer();
        for (w, h) in [(2880, 1800), (3840, 2160)] {
            let data = std::rc::Rc::new(vec![255; w * h * 4]);
            let size = (w as i32, h as i32).into();
            let mut upload = ScreensaverUpload::new(size, data.clone());
            for reuse in [false, true] {
                let start = Instant::now();
                for i in 0..90 {
                    let mut pixels = (*data).clone();
                    pixels[0] = i as u8;
                    let pixels = std::rc::Rc::new(pixels);
                    if reuse {
                        upload.update(size, pixels);
                    } else {
                        upload = ScreensaverUpload::new(size, pixels);
                    }
                    let _element = MemoryRenderBufferRenderElement::from_buffer(
                        &mut gpu,
                        (0.0, 0.0),
                        &upload.buffer,
                        None,
                        None,
                        None,
                        Kind::Unspecified,
                    )
                    .unwrap();
                }
                eprintln!(
                    "upload {w}x{h} reuse={reuse}: {} us/frame",
                    start.elapsed().as_micros() / 90
                );
            }
        }
    }

    fn pixels(
        renderer: &mut GlesRenderer,
        texture: &GlesTexture,
        size: Size<i32, Physical>,
    ) -> Vec<u8> {
        let mapping = renderer
            .copy_texture(
                texture,
                Rectangle::from_size((size.w, size.h).into()),
                Fourcc::Argb8888,
            )
            .unwrap();
        renderer.map_texture(&mapping).unwrap().to_vec()
    }

    #[test]
    #[ignore = "requires EGL; regression for overlapping scanout damage alpha blending"]
    fn overlapping_settings_redraws_keep_background_brightness() {
        let mut gpu = test_renderer();
        let size: Size<i32, Physical> = (32, 24).into();
        let full = Rectangle::from_size(size);
        let overlapping = vec![full, full, Rectangle::new((3, 4).into(), (12, 10).into())];
        let normalized = disjoint_output_damage(overlapping.clone(), size);
        let mut images = Vec::new();
        for damage in [vec![full], overlapping, normalized] {
            let mut texture = gpu
                .create_buffer(Fourcc::Argb8888, (32, 24).into())
                .unwrap();
            {
                let mut target = gpu.bind(&mut texture).unwrap();
                let mut frame = gpu.render(&mut target, size, Transform::Normal).unwrap();
                frame.clear(Color32F::BLACK, &[full]).unwrap();
                let element = solid_color_rect_element(core_rect(size), 1.0, [0.2, 0.4, 0.6, 0.5]);
                draw_render_elements::<GlesRenderer, _, _>(&mut frame, 1.0, &[element], &damage)
                    .unwrap();
                frame.finish().unwrap().wait().unwrap();
            }
            images.push(pixels(&mut gpu, &texture, size));
        }
        assert_ne!(
            images[0], images[1],
            "raw overlap must reproduce the brightness bug"
        );
        assert_eq!(
            images[0], images[2],
            "normalized damage must blend exactly once"
        );
    }

    fn compare(a: &[u8], b: &[u8], name: &str) {
        assert_eq!(a.len(), b.len());
        let mut total = 0u64;
        let mut bad = 0;
        for (a, b) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
            let delta = (0..3)
                .map(|c| a[c].abs_diff(b[c]) as u64)
                .collect::<Vec<_>>();
            total += delta.iter().sum::<u64>();
            bad += usize::from(delta.iter().any(|d| *d > 12));
        }
        let mean = total as f64 / (a.len() / 4 * 3) as f64;
        eprintln!(
            "{name}: mean={mean:.4}, differing pixels={bad}/{}",
            a.len() / 4
        );
        assert!(mean < 1.0, "{name}: mean={mean}");
        assert!(bad <= a.len() / 4 / 100, "{name}: differing pixels={bad}");
    }
    #[test]
    #[ignore = "requires EGL; shared Workspace scene and live Overview texture parity"]
    fn shared_scene_and_overview_match_cpu() {
        let mut gpu = test_renderer();
        let mut cpu = PixmanRenderer::new().unwrap();
        for scale in [1.0, 1.5, 2.0] {
            let size: Size<i32, Physical> = (800, 500).into();
            let output = core_rect(logical_output_size(size, (scale * 100.0) as u16));
            let workspace =
                Workspace::new(WorkspaceId(1), "Parity", output, outpost_tokens::RAIL_WIDTH);
            let mut wallpaper = Vec::new();
            for y in 0..size.h {
                for x in 0..size.w {
                    wallpaper.extend_from_slice(&[
                        (x % 190 + 20) as u8,
                        (y % 180 + 30) as u8,
                        70,
                        255,
                    ]);
                }
            }
            let mut buffers = WorkspaceBuffers {
                gpu: None,
                framebuffer: MemoryRenderBuffer::new(
                    Fourcc::Xrgb8888,
                    (size.w, size.h),
                    1,
                    Transform::Normal,
                    None,
                ),
                wallpaper: MemoryRenderBuffer::from_slice(
                    &wallpaper,
                    Fourcc::Argb8888,
                    (size.w, size.h),
                    1,
                    Transform::Normal,
                    None,
                ),
                tint: workspace_tint("ember-reach"),
            };
            let palette = outpost_tokens::workspace_palette(
                Default::default(),
                Default::default(),
                outpost_tokens::Appearance::Dark,
                None,
            );
            let preview = Some(CoreRect::new(110, 60, 220, 180));
            render_workspace(
                &mut cpu,
                None,
                &mut buffers,
                &workspace,
                &[],
                &[],
                0,
                output,
                size,
                scale,
                palette,
                None,
                preview,
            )
            .unwrap();
            let mut reference = Vec::new();
            buffers
                .framebuffer
                .render()
                .draw(|bytes| -> std::result::Result<_, io::Error> {
                    reference.extend_from_slice(bytes);
                    Ok(Vec::new())
                })
                .unwrap();
            let mut texture = gpu
                .create_buffer(Fourcc::Xrgb8888, (size.w, size.h).into())
                .unwrap();
            {
                let mut target = gpu.bind(&mut texture).unwrap();
                draw_workspace(
                    &mut gpu,
                    &mut target,
                    &buffers.wallpaper,
                    &workspace,
                    &[],
                    &[],
                    0,
                    output,
                    size,
                    scale,
                    palette,
                    None,
                    preview,
                )
                .unwrap();
            }
            compare(
                &reference,
                &pixels(&mut gpu, &texture, size),
                &format!("workspace scale {scale}"),
            );
            buffers.gpu = Some(TextureRenderBuffer::from_texture(
                &gpu,
                texture,
                1,
                Transform::Normal,
                None,
            ));
            // Changing content must be sampled from the authoritative GPU target,
            // with the same source and transition geometry as CPU Overview.
            let mut view = workspace_views(
                &[workspace],
                &[true],
                logical_output_size(size, (scale * 100.0) as u16),
                ViewMode::Overview,
            )
            .remove(0);
            view.alpha = 0.73;
            let element = gpu.workspace_element(&buffers, &view, scale).unwrap();
            let mut result = gpu
                .create_buffer(Fourcc::Xrgb8888, (size.w, size.h).into())
                .unwrap();
            {
                let mut target = gpu.bind(&mut result).unwrap();
                let mut frame = gpu.render(&mut target, size, Transform::Normal).unwrap();
                frame
                    .clear(Color32F::BLACK, &[Rectangle::from_size(size)])
                    .unwrap();
                draw_render_elements(&mut frame, scale, &[element], &[Rectangle::from_size(size)])
                    .unwrap();
                frame.finish().unwrap().wait().unwrap();
            }
            let mut image = pixman::Image::new(
                pixman::FormatCode::X8R8G8B8,
                size.w as usize,
                size.h as usize,
                true,
            )
            .unwrap();
            let element = cpu.workspace_element(&buffers, &view, scale).unwrap();
            {
                let mut target = cpu.bind(&mut image).unwrap();
                let mut frame = cpu.render(&mut target, size, Transform::Normal).unwrap();
                frame
                    .clear(Color32F::BLACK, &[Rectangle::from_size(size)])
                    .unwrap();
                draw_render_elements(&mut frame, scale, &[element], &[Rectangle::from_size(size)])
                    .unwrap();
                frame.finish().unwrap().wait().unwrap();
            }
            compare(
                unsafe {
                    std::slice::from_raw_parts(
                        image.data().cast::<u8>(),
                        size.w as usize * size.h as usize * 4,
                    )
                },
                &pixels(&mut gpu, &result, size),
                &format!("overview scale {scale}"),
            );
        }
    }
}
