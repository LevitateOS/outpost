//! Cursor-plane support for the existing legacy KMS output. Client-provided
//! cursors retain the shared scene path; unsupported ioctls use software cursors.
use super::*;
use smithay::reexports::drm::{Device, DriverCapability};

/// Shape and scale of the pointer image.
pub(super) type ImageKey = (CursorShape, u64);

pub(super) struct HardwareCursor {
    device: DrmDeviceFd,
    crtc: crtc::Handle,
    buffer: control::dumbbuffer::DumbBuffer,
    size: (u32, u32),
    image: Option<ImageKey>,
    pixels: Vec<u8>,
    position: (i32, i32),
    visible: bool,
}
impl HardwareCursor {
    pub fn new(device: &drm::DrmDevice, crtc: crtc::Handle) -> io::Result<Self> {
        let width = device
            .get_driver_capability(DriverCapability::CursorWidth)
            .unwrap_or(64);
        let height = device
            .get_driver_capability(DriverCapability::CursorHeight)
            .unwrap_or(64);
        if !(1..=512).contains(&width) || !(1..=512).contains(&height) {
            return Err(io::Error::other("unsupported cursor dimensions"));
        }
        let size = (width as u32, height as u32);
        let buffer = device.create_dumb_buffer(size, DrmFourcc::Argb8888, 32)?;
        Ok(Self {
            device: device.device_fd().clone(),
            crtc,
            buffer,
            size,
            image: None,
            pixels: Vec::new(),
            position: (0, 0),
            visible: false,
        })
    }
    pub fn visible(&self) -> bool {
        self.visible
    }
    pub fn invalidate(&mut self) {
        self.image = None;
    }
    // These ioctls operate the cursor plane without a primary-plane repaint.
    // They match the legacy set_crtc/page_flip output used by this compositor.
    #[allow(deprecated)]
    pub fn hide(&mut self) -> io::Result<()> {
        self.device
            .set_cursor::<control::dumbbuffer::DumbBuffer>(self.crtc, None)?;
        self.visible = false;
        Ok(())
    }
    #[allow(deprecated)]
    pub fn update(
        &mut self,
        shape: Option<CursorShape>,
        point: Point<f64, Logical>,
        scale: f64,
    ) -> io::Result<bool> {
        let Some(shape) = shape else {
            if self.visible {
                self.hide()?;
            }
            return Ok(false);
        };
        let Some((width, height)) = cursor_dimensions(scale, self.size) else {
            if self.visible {
                self.hide()?;
            }
            return Ok(false);
        };
        let key = (shape, scale.to_bits());
        let changed = self.image != Some(key);
        if changed {
            let data = if shape == CursorShape::Arrow {
                default_cursor_pixels()
            } else {
                resize_cursor_pixels(shape)
            };
            let image = cairo::ImageSurface::create_for_data(
                data,
                cairo::Format::ARgb32,
                CURSOR_WIDTH as i32,
                CURSOR_HEIGHT as i32,
                CURSOR_WIDTH as i32 * 4,
            )
            .map_err(io::Error::other)?;
            let mut scaled = cairo::ImageSurface::create(
                cairo::Format::ARgb32,
                self.size.0 as i32,
                self.size.1 as i32,
            )
            .map_err(io::Error::other)?;
            let c = cairo::Context::new(&scaled).map_err(io::Error::other)?;
            c.scale(scale, scale);
            c.set_source_surface(&image, 0.0, 0.0)
                .map_err(io::Error::other)?;
            c.paint().map_err(io::Error::other)?;
            drop(c);
            self.pixels = scaled.data().map_err(io::Error::other)?.to_vec();
            let stride = self.buffer.pitch() as usize;
            let mut mapping = self.device.map_dumb_buffer(&mut self.buffer)?;
            let target = mapping.as_mut();
            target.fill(0);
            for y in 0..height as usize {
                let source = y * self.size.0 as usize * 4;
                target[y * stride..y * stride + width as usize * 4]
                    .copy_from_slice(&self.pixels[source..source + width as usize * 4]);
            }
            self.image = Some(key);
        }
        let point = compositor_cursor_location(point, shape).to_physical(scale);
        let position = (point.x.round() as i32, point.y.round() as i32);
        if position != self.position || !self.visible {
            self.device.move_cursor(self.crtc, position)?;
            self.position = position;
        }
        // No plane ioctls while the cursor is unchanged and idle.
        if changed || !self.visible {
            self.device.set_cursor(self.crtc, Some(&self.buffer))?;
        }
        self.visible = true;
        Ok(true)
    }
    fn hot_spot((shape, scale): ImageKey) -> i32 {
        if shape == CursorShape::Arrow {
            0
        } else {
            (12.0 * f64::from_bits(scale)).round() as i32
        }
    }
    /// The visible pointer's image key and hot spot position.
    pub fn announced(&self) -> Option<(ImageKey, (i32, i32))> {
        let key = self.image.filter(|_| self.visible)?;
        let hot = Self::hot_spot(key);
        Some((key, (self.position.0 + hot, self.position.1 + hot)))
    }
    pub fn remote_image(&self) -> Option<outpost_platform::remote_desktop::CursorImage> {
        let key = self.image?;
        let (width, height) = cursor_dimensions(f64::from_bits(key.1), self.size)?;
        Some(remote::cursor_image(
            width,
            height,
            Self::hot_spot(key),
            self.size.0 as usize * 4,
            &self.pixels,
        ))
    }
    pub fn overlay_capture(&self, capture: &mut hardware_keys::Capture) {
        if !self.visible {
            return;
        }
        for y in 0..self.size.1 as i32 {
            for x in 0..self.size.0 as i32 {
                let (dx, dy) = (x + self.position.0, y + self.position.1);
                if dx < 0 || dy < 0 || dx >= capture.width || dy >= capture.height {
                    continue;
                }
                let src = (y as usize * self.size.0 as usize + x as usize) * 4;
                let dst = dy as usize * capture.stride as usize + dx as usize * 4;
                let alpha = self.pixels[src + 3] as u16;
                for channel in 0..3 {
                    capture.pixels[dst + channel] = (self.pixels[src + channel] as u16
                        + (capture.pixels[dst + channel] as u16 * (255 - alpha) + 127) / 255)
                        .min(255) as u8;
                }
            }
        }
    }
}
impl Drop for HardwareCursor {
    fn drop(&mut self) {
        let _ = self.hide();
        let _ = self.device.destroy_dumb_buffer(self.buffer);
    }
}
fn cursor_dimensions(scale: f64, limit: (u32, u32)) -> Option<(u32, u32)> {
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let w = (CURSOR_WIDTH as f64 * scale).ceil();
    let h = (CURSOR_HEIGHT as f64 * scale).ceil();
    (w <= limit.0 as f64 && h <= limit.1 as f64).then_some((w as u32, h as u32))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cursor_sizes_respect_scale_and_hardware_limits() {
        assert_eq!(
            cursor_dimensions(1.0, (64, 64)),
            Some((CURSOR_WIDTH as u32, CURSOR_HEIGHT as u32))
        );
        assert_eq!(
            cursor_dimensions(2.0, (128, 128)),
            Some((CURSOR_WIDTH as u32 * 2, CURSOR_HEIGHT as u32 * 2))
        );
        assert!(cursor_dimensions(10.0, (64, 64)).is_none());
        assert!(cursor_dimensions(f64::NAN, (64, 64)).is_none());
        assert!(cursor_dimensions(0.0, (64, 64)).is_none());
    }
}
