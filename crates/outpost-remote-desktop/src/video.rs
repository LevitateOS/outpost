//! One PipeWire video source per session, fed from the shared frame.
use crate::link::{Memory, SharedFrame};
use outpost_platform::remote_desktop::{CursorImage, Rect};
use pipewire::{
    self as pw,
    properties::properties,
    spa::{
        self,
        param::{
            ParamType,
            format::{FormatProperties, MediaSubtype, MediaType},
            video::VideoFormat,
        },
        pod::{ChoiceValue, Object, Pod, Property, Value, object, property},
        sys,
        utils::{Choice, ChoiceEnum, ChoiceFlags, Fraction, Id, Rectangle, SpaTypes},
    },
    stream::{StreamFlags, StreamListener, StreamRc, StreamState},
};
use std::{cell::Cell, io, mem::size_of, rc::Rc};

const DAMAGE_RECTS: usize = 16;
const CURSOR_SIDE: usize = 256;
const CURSOR_META: usize = size_of::<sys::spa_meta_cursor>()
    + size_of::<sys::spa_meta_bitmap>()
    + CURSOR_SIDE * CURSOR_SIDE * 4;

/// The pointer as the stream announces it.
#[derive(Clone, Default)]
pub struct Cursor {
    pub x: i32,
    pub y: i32,
    pub image: Option<Rc<CursorImage>>,
}

pub struct VideoStream {
    // The listener's callbacks must go before the stream does.
    _listener: StreamListener<()>,
    stream: StreamRc,
    streaming: Rc<Cell<bool>>,
    damage: Vec<Rect>,
    cursor_dirty: bool,
    image_dirty: bool,
    sequence: u64,
}

impl VideoStream {
    /// `ready` gets the node ID once, or an error text.
    pub fn new(
        core: &pw::core::CoreRc,
        width: u32,
        height: u32,
        ready: impl Fn(Result<u32, String>) + 'static,
        started: impl Fn() + 'static,
    ) -> Result<Self, pw::Error> {
        let stream = StreamRc::new(
            core.clone(),
            "outpost-remote-desktop",
            properties! {
                *pw::keys::MEDIA_CLASS => "Video/Source",
                *pw::keys::NODE_NAME => "outpost-remote-desktop",
                *pw::keys::NODE_DESCRIPTION => "Outpost desktop",
            },
        )?;
        let streaming = Rc::new(Cell::new(false));
        let state = streaming.clone();
        let listener = stream
            .add_local_listener::<()>()
            .state_changed(move |stream, (), _, new| {
                tracing::debug!(?new, "video stream state");
                match new {
                    StreamState::Paused => {
                        state.set(false);
                        ready(Ok(stream.node_id()));
                    }
                    StreamState::Streaming => {
                        state.set(true);
                        started();
                    }
                    StreamState::Error(error) => {
                        state.set(false);
                        ready(Err(error));
                    }
                    _ => state.set(false),
                }
            })
            .param_changed(move |stream, (), id, param| {
                if id != ParamType::Format.as_raw() || param.is_none() {
                    return;
                }
                let params = buffer_params(width, height);
                let mut pods = params
                    .iter()
                    .filter_map(|bytes| Pod::from_bytes(bytes))
                    .collect::<Vec<_>>();
                if let Err(error) = stream.update_params(&mut pods) {
                    tracing::warn!(%error, "video buffers could not be negotiated");
                }
            })
            // Every buffer has its own memory. Memory from PipeWire shares one file
            // for all buffers, and KRDP's library reads that from its start.
            .add_buffer(move |_, (), buffer| {
                // SAFETY: PipeWire passes a new buffer that nothing else uses yet.
                if let Err(error) = unsafe { attach(buffer, width, height) } {
                    tracing::warn!(%error, "no memory for a video buffer");
                }
            })
            .remove_buffer(|_, (), buffer| {
                // SAFETY: `attach` put this value there, or it is null.
                unsafe {
                    let memory = std::mem::replace(&mut (*buffer).user_data, std::ptr::null_mut());
                    if !memory.is_null() {
                        drop(Box::from_raw(memory.cast::<Memory>()));
                    }
                }
            })
            .register()?;
        let format = serialize(format_param(width, height));
        let mut params = [Pod::from_bytes(&format).ok_or(pw::Error::CreationFailed)?];
        stream.connect(
            spa::utils::Direction::Output,
            None,
            StreamFlags::DRIVER | StreamFlags::ALLOC_BUFFERS,
            &mut params,
        )?;
        Ok(Self {
            _listener: listener,
            stream,
            streaming,
            damage: Vec::new(),
            cursor_dirty: true,
            image_dirty: true,
            sequence: 0,
        })
    }

    pub fn damage(&mut self, rects: &[Rect]) {
        self.damage.extend_from_slice(rects);
    }

    /// The whole picture and the pointer are news to this viewer.
    pub fn everything(&mut self, frame: &SharedFrame) {
        self.damage.clear();
        self.damage.push(Rect {
            x: 0,
            y: 0,
            width: frame.width,
            height: frame.height,
        });
        self.cursor_moved(true);
    }

    pub fn cursor_moved(&mut self, image_changed: bool) {
        self.cursor_dirty = true;
        self.image_dirty |= image_changed;
    }

    /// Whether a frame still waits for a free buffer of a running consumer.
    pub fn owes_frame(&self) -> bool {
        self.streaming.get() && !self.damage.is_empty()
    }

    /// Whether anything, also a pointer position, waits for a free buffer.
    pub fn waits(&self) -> bool {
        self.streaming.get() && (!self.damage.is_empty() || self.cursor_dirty)
    }

    pub fn push(&mut self, frame: &SharedFrame, cursor: &Cursor) {
        if !self.waits() {
            return;
        }
        // SAFETY: the buffer goes back to its stream below on every path, and
        // is only used on the loop thread that owns the stream.
        let buffer = unsafe { self.stream.dequeue_raw_buffer() };
        if buffer.is_null() {
            return;
        }
        // SAFETY: PipeWire keeps a dequeued buffer valid until it is queued.
        let written = unsafe { self.fill((*buffer).buffer, frame, cursor) };
        // SAFETY: this is the buffer dequeued above.
        unsafe { self.stream.queue_raw_buffer(buffer) };
        if let Err(error) = written {
            tracing::warn!(%error, "a video buffer was unusable");
        }
        self.damage.clear();
        self.cursor_dirty = false;
        self.image_dirty = false;
        if self.stream.is_driving()
            && let Err(error) = self.stream.trigger_process()
        {
            tracing::debug!(%error, "video cycle not started");
        }
    }

    /// # Safety
    /// `buffer` must be a dequeued buffer of this stream.
    unsafe fn fill(
        &mut self,
        buffer: *mut sys::spa_buffer,
        frame: &SharedFrame,
        cursor: &Cursor,
    ) -> io::Result<()> {
        let full = Rect {
            x: 0,
            y: 0,
            width: frame.width,
            height: frame.height,
        };
        let length = frame.stride() * frame.height as usize;
        // SAFETY: PipeWire allocated these structures; every size is checked
        // before the memory behind it is written.
        unsafe {
            let buffer = &mut *buffer;
            if buffer.n_datas == 0 {
                return Err(io::Error::other("no data block"));
            }
            let data = &mut *buffer.datas;
            let chunk = &mut *data.chunk;
            chunk.offset = 0;
            chunk.stride = frame.stride() as i32;
            // An empty chunk says that only the pointer moved.
            chunk.size = 0;
            chunk.flags = sys::SPA_CHUNK_FLAG_CORRUPTED as i32;
            if !self.damage.is_empty() {
                if data.data.is_null() || (data.maxsize as usize) < length {
                    return Err(io::Error::other("the data block is too small"));
                }
                // Buffers rotate, so each one gets the whole current frame.
                frame.copy(
                    full,
                    std::slice::from_raw_parts_mut(data.data.cast::<u8>(), length),
                );
                chunk.size = length as u32;
                chunk.flags = 0;
            }
            for meta in std::slice::from_raw_parts_mut(buffer.metas, buffer.n_metas as usize) {
                let size = meta.size as usize;
                if meta.type_ == sys::SPA_META_Header && size >= size_of::<sys::spa_meta_header>() {
                    let header = &mut *meta.data.cast::<sys::spa_meta_header>();
                    header.flags = 0;
                    header.offset = 0;
                    header.pts = monotonic_nanoseconds();
                    header.dts_offset = 0;
                    header.seq = self.sequence;
                    self.sequence += 1;
                } else if meta.type_ == sys::SPA_META_VideoDamage {
                    write_damage(meta, &self.damage, full);
                } else if meta.type_ == sys::SPA_META_Cursor
                    && size >= size_of::<sys::spa_meta_cursor>()
                {
                    write_cursor(meta, cursor, self.image_dirty);
                }
            }
        }
        Ok(())
    }
}

/// # Safety
/// `buffer` must be a buffer PipeWire is adding to a stream that allocates.
unsafe fn attach(buffer: *mut pw::sys::pw_buffer, width: u32, height: u32) -> io::Result<()> {
    let memory = Memory::new(width, height)?;
    // SAFETY: the caller passes a valid buffer; its data blocks are counted.
    unsafe {
        let spa = &mut *(*buffer).buffer;
        if spa.n_datas == 0 {
            return Err(io::Error::other("no data block"));
        }
        let data = &mut *spa.datas;
        if data.type_ & (1 << sys::SPA_DATA_MemFd) == 0 {
            return Err(io::Error::other("the viewer does not take shared memory"));
        }
        data.type_ = sys::SPA_DATA_MemFd;
        data.flags = sys::SPA_DATA_FLAG_READWRITE | sys::SPA_DATA_FLAG_MAPPABLE;
        data.fd = memory.descriptor().into();
        data.mapoffset = 0;
        data.maxsize = memory.length() as u32;
        data.data = memory.address();
        (*buffer).user_data = Box::into_raw(Box::new(memory)).cast();
    }
    Ok(())
}

/// # Safety
/// `meta` must describe writable memory of its stated size.
unsafe fn write_damage(meta: &mut sys::spa_meta, damage: &[Rect], full: Rect) {
    let capacity = meta.size as usize / size_of::<sys::spa_meta_region>();
    let whole = [full];
    let rects = if damage.len() > capacity {
        &whole
    } else {
        damage
    };
    for index in 0..capacity {
        // An empty region ends the list.
        let rect = rects.get(index).copied().unwrap_or(Rect {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        });
        // SAFETY: index is below the number of regions that fit.
        let region = unsafe { &mut (*meta.data.cast::<sys::spa_meta_region>().add(index)).region };
        region.position.x = rect.x as i32;
        region.position.y = rect.y as i32;
        region.size.width = rect.width;
        region.size.height = rect.height;
    }
}

/// # Safety
/// `meta` must describe writable memory large enough for a `spa_meta_cursor`.
unsafe fn write_cursor(meta: &mut sys::spa_meta, cursor: &Cursor, with_image: bool) {
    let header = size_of::<sys::spa_meta_cursor>();
    let bitmap = size_of::<sys::spa_meta_bitmap>();
    // A desktop-drawn pointer is announced as one transparent pixel.
    let transparent = CursorImage {
        width: 1,
        height: 1,
        hot_x: 0,
        hot_y: 0,
        pixels: vec![0; 4],
    };
    let image = cursor.image.as_deref().unwrap_or(&transparent);
    let fits = header + bitmap + image.pixels.len() <= meta.size as usize;
    // SAFETY: every write stays inside the size checked above.
    unsafe {
        let target = &mut *meta.data.cast::<sys::spa_meta_cursor>();
        target.id = 1;
        target.flags = 0;
        target.position.x = cursor.x;
        target.position.y = cursor.y;
        target.hotspot.x = image.hot_x;
        target.hotspot.y = image.hot_y;
        target.bitmap_offset = 0;
        if with_image && fits {
            target.bitmap_offset = header as u32;
            let base = meta.data.cast::<u8>().add(header);
            let description = &mut *base.cast::<sys::spa_meta_bitmap>();
            description.format = VideoFormat::BGRA.as_raw();
            description.size.width = image.width;
            description.size.height = image.height;
            description.stride = image.width as i32 * 4;
            description.offset = bitmap as u32;
            std::ptr::copy_nonoverlapping(
                image.pixels.as_ptr(),
                base.add(bitmap),
                image.pixels.len(),
            );
        }
    }
}

fn monotonic_nanoseconds() -> i64 {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: clock_gettime fills the timespec it is given.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut time) };
    time.tv_sec * 1_000_000_000 + time.tv_nsec
}

fn serialize(object: Object) -> Vec<u8> {
    spa::pod::serialize::PodSerializer::serialize(
        io::Cursor::new(Vec::new()),
        &Value::Object(object),
    )
    .expect("a pod built from constants serializes")
    .0
    .into_inner()
}

fn format_param(width: u32, height: u32) -> Object {
    object!(
        SpaTypes::ObjectParamFormat,
        ParamType::EnumFormat,
        property!(FormatProperties::MediaType, Id, MediaType::Video),
        property!(FormatProperties::MediaSubtype, Id, MediaSubtype::Raw),
        property!(FormatProperties::VideoFormat, Id, VideoFormat::BGRx),
        property!(
            FormatProperties::VideoSize,
            Rectangle,
            Rectangle { width, height }
        ),
        // Frames come when the desktop changes, not at a fixed rate.
        property!(
            FormatProperties::VideoFramerate,
            Fraction,
            Fraction { num: 0, denom: 1 }
        ),
        property!(
            FormatProperties::VideoMaxFramerate,
            Choice,
            Range,
            Fraction,
            Fraction { num: 60, denom: 1 },
            Fraction { num: 1, denom: 1 },
            Fraction { num: 60, denom: 1 }
        ),
    )
}

fn range(default: usize, min: usize, max: usize) -> Value {
    Value::Choice(ChoiceValue::Int(Choice(
        ChoiceFlags::empty(),
        ChoiceEnum::Range {
            default: default as i32,
            min: min as i32,
            max: max as i32,
        },
    )))
}

fn meta_param(kind: u32, size: Value) -> Vec<u8> {
    serialize(Object {
        type_: sys::SPA_TYPE_OBJECT_ParamMeta,
        id: sys::SPA_PARAM_Meta,
        properties: vec![
            Property::new(sys::SPA_PARAM_META_type, Value::Id(Id(kind))),
            Property::new(sys::SPA_PARAM_META_size, size),
        ],
    })
}

fn buffer_params(width: u32, height: u32) -> Vec<Vec<u8>> {
    let stride = width as i32 * 4;
    let region = size_of::<sys::spa_meta_region>();
    vec![
        serialize(Object {
            type_: sys::SPA_TYPE_OBJECT_ParamBuffers,
            id: sys::SPA_PARAM_Buffers,
            properties: vec![
                Property::new(sys::SPA_PARAM_BUFFERS_buffers, range(4, 2, 8)),
                Property::new(sys::SPA_PARAM_BUFFERS_blocks, Value::Int(1)),
                Property::new(
                    sys::SPA_PARAM_BUFFERS_size,
                    Value::Int(stride * height as i32),
                ),
                Property::new(sys::SPA_PARAM_BUFFERS_stride, Value::Int(stride)),
                Property::new(
                    sys::SPA_PARAM_BUFFERS_dataType,
                    Value::Choice(ChoiceValue::Int(Choice(
                        ChoiceFlags::empty(),
                        ChoiceEnum::Flags {
                            default: 1 << sys::SPA_DATA_MemFd,
                            flags: vec![],
                        },
                    ))),
                ),
            ],
        }),
        meta_param(
            sys::SPA_META_Header,
            Value::Int(size_of::<sys::spa_meta_header>() as i32),
        ),
        meta_param(
            sys::SPA_META_VideoDamage,
            range(region * DAMAGE_RECTS, region, region * DAMAGE_RECTS),
        ),
        meta_param(
            sys::SPA_META_Cursor,
            range(CURSOR_META, size_of::<sys::spa_meta_cursor>(), CURSOR_META),
        ),
    ]
}
