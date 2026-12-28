//! The service's end of the compositor connection.
use outpost_platform::remote_desktop::{Rect, Request};
use std::{
    fs::File,
    io::{self, Write},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::net::UnixStream,
    },
    sync::{Arc, Mutex},
};

/// Sends requests from any thread.
#[derive(Clone)]
pub struct Link(Arc<Mutex<UnixStream>>);

impl Link {
    pub fn new(socket: UnixStream) -> Self {
        Self(Arc::new(Mutex::new(socket)))
    }

    pub fn send(&self, request: Request) {
        let mut socket = self.0.lock().unwrap_or_else(|error| error.into_inner());
        // A lost compositor also closes the reading side, which ends the service.
        let _ = socket.write_all(request.encode().as_bytes());
    }
}

/// Bytes of one 32-bit frame, for sizes a display can have.
fn frame_length(width: u32, height: u32) -> Option<usize> {
    if !(1..=16_384).contains(&width) || !(1..=16_384).contains(&height) {
        return None;
    }
    Some(width as usize * height as usize * 4)
}

/// Memory for one frame that a viewer maps through its descriptor.
pub struct Memory {
    file: File,
    address: *mut libc::c_void,
    length: usize,
}

impl Memory {
    pub fn new(width: u32, height: u32) -> io::Result<Self> {
        let length = frame_length(width, height)
            .ok_or_else(|| io::Error::other("the frame size is out of range"))?;
        // SAFETY: memfd_create returns a new descriptor that File then owns, and
        // the mapping covers exactly the length the file was given.
        unsafe {
            let descriptor =
                libc::memfd_create(c"outpost-remote-video".as_ptr(), libc::MFD_CLOEXEC);
            if descriptor < 0 {
                return Err(io::Error::last_os_error());
            }
            let file = File::from_raw_fd(descriptor);
            file.set_len(length as u64)?;
            let address = libc::mmap(
                std::ptr::null_mut(),
                length,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                descriptor,
                0,
            );
            if address == libc::MAP_FAILED {
                return Err(io::Error::last_os_error());
            }
            Ok(Self {
                file,
                address,
                length,
            })
        }
    }

    pub fn descriptor(&self) -> i32 {
        self.file.as_raw_fd()
    }

    pub fn length(&self) -> usize {
        self.length
    }

    pub fn address(&self) -> *mut libc::c_void {
        self.address
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        // SAFETY: this is the mapping made in `new`.
        unsafe {
            libc::munmap(self.address, self.length);
        }
    }
}

/// Read-only view of the frame the compositor shares.
pub struct SharedFrame {
    address: *mut libc::c_void,
    pub width: u32,
    pub height: u32,
}

impl SharedFrame {
    pub fn map(file: &impl AsRawFd, width: u32, height: u32) -> io::Result<Self> {
        let length = frame_length(width, height)
            .ok_or_else(|| io::Error::other("the frame size is out of range"))?;
        // SAFETY: fstat writes one stat into properly sized storage.
        let size = unsafe {
            let mut stat = std::mem::zeroed::<libc::stat>();
            if libc::fstat(file.as_raw_fd(), &raw mut stat) != 0 {
                return Err(io::Error::last_os_error());
            }
            stat.st_size
        };
        if usize::try_from(size).ok().is_none_or(|size| size < length) {
            return Err(io::Error::other("the shared frame is too small"));
        }
        // SAFETY: a new read-only mapping of a descriptor that is large enough.
        let address = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                length,
                libc::PROT_READ,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                0,
            )
        };
        if address == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            address,
            width,
            height,
        })
    }

    pub fn stride(&self) -> usize {
        self.width as usize * 4
    }

    /// Copies one rectangle into a buffer laid out like the frame.
    pub fn copy(&self, rect: Rect, target: &mut [u8]) {
        let stride = self.stride();
        if !rect.fits(self.width, self.height) || target.len() < stride * self.height as usize {
            return;
        }
        let start = rect.x as usize * 4;
        let length = rect.width as usize * 4;
        for y in rect.y as usize..(rect.y + rect.height) as usize {
            let offset = y * stride + start;
            // SAFETY: the rectangle lies inside both the mapping and the target,
            // and the compositor does not write until it gets FrameDone.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    self.address.cast::<u8>().add(offset),
                    target.as_mut_ptr().add(offset),
                    length,
                );
            }
        }
    }
}

impl Drop for SharedFrame {
    fn drop(&mut self) {
        // SAFETY: the mapping was created by `map` with this length.
        unsafe {
            libc::munmap(self.address, self.stride() * self.height as usize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_changed_parts_are_copied() {
        let memory = Memory::new(4, 2).unwrap();
        // SAFETY: the mapping is this long and nothing else uses it.
        unsafe { std::slice::from_raw_parts_mut(memory.address.cast::<u8>(), memory.length) }
            .fill(7);
        let frame = SharedFrame::map(&memory.file, 4, 2).unwrap();
        let mut target = vec![0; 32];
        let rect = |x, y| Rect {
            x,
            y,
            width: 2,
            height: 1,
        };
        frame.copy(rect(1, 1), &mut target);
        let expected = (0..32)
            .map(|i| if (20..28).contains(&i) { 7 } else { 0 })
            .collect::<Vec<u8>>();
        assert_eq!(target, expected);
        frame.copy(rect(3, 0), &mut target);
        assert_eq!(target, expected);
        assert!(SharedFrame::map(&memory.file, 4, 3).is_err());
        assert!(Memory::new(0, 5).is_err());
    }
}
