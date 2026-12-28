//! The service's end of the compositor connection.
use outpost_platform::remote_desktop::{Rect, Request};
use std::{
    io::{self, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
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

/// Read-only view of the frame the compositor shares.
pub struct SharedFrame {
    address: *mut libc::c_void,
    pub width: u32,
    pub height: u32,
}

impl SharedFrame {
    pub fn map(file: &impl AsRawFd, width: u32, height: u32) -> io::Result<Self> {
        let length = Self::length(width, height)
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

    fn length(width: u32, height: u32) -> Option<usize> {
        if !(1..=16_384).contains(&width) || !(1..=16_384).contains(&height) {
            return None;
        }
        Some(width as usize * height as usize * 4)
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
