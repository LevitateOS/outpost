//! Decode wallpaper thumbnails off GTK's thread, one at a time.
use super::*;
use std::sync::{OnceLock, mpsc};

#[derive(Clone)]
struct Pixels {
    bytes: Vec<u8>,
    width: i32,
    height: i32,
    stride: usize,
    alpha: bool,
}
struct Job {
    path: PathBuf,
    reply: mpsc::Sender<Option<Pixels>>,
}
fn decode(path: &Path) -> Option<Pixels> {
    let image = gdk_pixbuf::Pixbuf::from_file_at_scale(path, 288, 162, true).ok()?;
    Some(Pixels {
        bytes: image.read_pixel_bytes().as_ref().to_vec(),
        width: image.width(),
        height: image.height(),
        stride: image.rowstride() as usize,
        alpha: image.has_alpha(),
    })
}
fn worker() -> &'static mpsc::Sender<Job> {
    static WORKER: OnceLock<mpsc::Sender<Job>> = OnceLock::new();
    WORKER.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Job>();
        std::thread::spawn(move || {
            let mut cache = HashMap::new();
            for job in rx {
                let stamp = fs::metadata(&job.path)
                    .ok()
                    .map(|m| (m.len(), m.modified().ok()));
                let key = (job.path.clone(), stamp);
                let pixels = if let Some(pixels) = cache.get(&key) {
                    Some(Pixels::clone(pixels))
                } else {
                    let pixels = decode(&job.path);
                    if let Some(pixels) = &pixels {
                        if cache.len() >= 64 {
                            cache.clear();
                        }
                        cache.insert(key, pixels.clone());
                    }
                    pixels
                };
                let _ = job.reply.send(pixels);
            }
        });
        tx
    })
}
pub fn picture(path: PathBuf) -> Picture {
    let picture = Picture::new();
    let weak = picture.downgrade();
    let (reply, receive) = mpsc::channel();
    let _ = worker().send(Job { path, reply });
    glib::timeout_add_local(Duration::from_millis(16), move || {
        let Some(picture) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        match receive.try_recv() {
            Ok(Some(pixels)) => {
                let format = if pixels.alpha {
                    gdk::MemoryFormat::R8g8b8a8
                } else {
                    gdk::MemoryFormat::R8g8b8
                };
                let texture = gdk::MemoryTexture::new(
                    pixels.width,
                    pixels.height,
                    format,
                    &glib::Bytes::from_owned(pixels.bytes),
                    pixels.stride,
                );
                picture.set_paintable(Some(&texture));
                glib::ControlFlow::Break
            }
            Ok(None) | Err(mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
            Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        }
    });
    picture
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previews_are_bounded_and_preserve_aspect_ratio() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/backgrounds/aurora-fold.png");
        let image = decode(&path).unwrap();
        assert!(image.width <= 288 && image.height <= 162);
        assert!(image.width > image.height);
        assert!(image.bytes.len() <= 288 * 162 * 4);
        assert!(decode(Path::new("/missing-outpost-preview.png")).is_none());
    }
}
