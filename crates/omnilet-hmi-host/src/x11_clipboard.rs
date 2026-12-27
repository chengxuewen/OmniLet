//! Track H D11: X11 CLIPBOARD/UTF8_STRING system clipboard backend.
use std::ffi::CString;
use std::os::raw::{c_int, c_long, c_uchar, c_ulong, c_void};
use std::ptr;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use x11_dl::xlib::{self, Display, XEvent, Xlib};

use crate::clipboard::{ClipboardBackend, ClipboardError};

const WORKER_POLL: Duration = Duration::from_millis(5);
const READ_TIMEOUT: Duration = Duration::from_millis(1000);
const REPLY_TIMEOUT: Duration = Duration::from_millis(3000);
const MAX_CLIPBOARD_BYTES: usize = 64 * 1024;

enum Command {
    Read(Sender<Result<Option<String>, ClipboardError>>),
    Write(String, Sender<Result<(), ClipboardError>>),
    Shutdown,
}

pub struct X11ClipboardBackend {
    tx: Sender<Command>,
    worker: Option<JoinHandle<()>>,
}

impl X11ClipboardBackend {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || worker_loop(rx));
        Self {
            tx,
            worker: Some(worker),
        }
    }

    fn request<T>(
        &self,
        make: impl FnOnce(Sender<Result<T, ClipboardError>>) -> Command,
    ) -> Result<T, ClipboardError> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(make(reply_tx))
            .map_err(|_| ClipboardError::Unavailable("x11 clipboard worker stopped".into()))?;
        match reply_rx.recv_timeout(REPLY_TIMEOUT) {
            Ok(result) => result,
            Err(_) => Err(ClipboardError::Io("x11 clipboard reply timeout".into())),
        }
    }
}

impl Default for X11ClipboardBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl ClipboardBackend for X11ClipboardBackend {
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError> {
        self.request(Command::Read)
    }
    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        self.request(|reply| Command::Write(text.to_string(), reply))
    }
}

impl Drop for X11ClipboardBackend {
    fn drop(&mut self) {
        let _ = self.tx.send(Command::Shutdown);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn unavailable(message: impl Into<String>) -> ClipboardError {
    ClipboardError::Unavailable(message.into())
}
fn io_error(message: impl Into<String>) -> ClipboardError {
    ClipboardError::Io(message.into())
}
fn c_string(name: &str) -> Result<CString, ClipboardError> {
    CString::new(name).map_err(|_| io_error(format!("x11 name {name} contains NUL")))
}

struct Worker {
    xlib: Xlib,
    display: *mut Display,
    window: xlib::Window,
    clipboard: xlib::Atom,
    utf8_string: xlib::Atom,
    targets: xlib::Atom,
    property: xlib::Atom,
    text: Option<String>,
    owns: bool,
}

impl Worker {
    fn open() -> Result<Self, ClipboardError> {
        let xlib = Xlib::open().map_err(|error| unavailable(format!("xlib open: {error}")))?;
        let display = unsafe { (xlib.XOpenDisplay)(ptr::null()) };
        if display.is_null() {
            return Err(unavailable("x11 display unavailable"));
        }
        let root = unsafe { (xlib.XDefaultRootWindow)(display) };
        let window = unsafe { (xlib.XCreateSimpleWindow)(display, root, 0, 0, 1, 1, 0, 0, 0) };
        if window == 0 {
            unsafe { (xlib.XCloseDisplay)(display) };
            return Err(unavailable("x11 clipboard window creation failed"));
        }
        unsafe {
            (xlib.XSelectInput)(display, window, xlib::PropertyChangeMask);
        }
        let atom = |name: &str| -> Result<xlib::Atom, ClipboardError> {
            let c_name = c_string(name)?;
            let atom = unsafe { (xlib.XInternAtom)(display, c_name.as_ptr(), 0) };
            if atom == 0 {
                Err(unavailable(format!("x11 atom {name} missing")))
            } else {
                Ok(atom)
            }
        };
        let clipboard = match atom("CLIPBOARD") {
            Ok(atom) => atom,
            Err(error) => {
                unsafe { (xlib.XCloseDisplay)(display) };
                return Err(error);
            }
        };
        let utf8_string = match atom("UTF8_STRING") {
            Ok(atom) => atom,
            Err(error) => {
                unsafe { (xlib.XCloseDisplay)(display) };
                return Err(error);
            }
        };
        let targets = match atom("TARGETS") {
            Ok(atom) => atom,
            Err(error) => {
                unsafe { (xlib.XCloseDisplay)(display) };
                return Err(error);
            }
        };
        let property = match atom("OMNILET_CLIPBOARD") {
            Ok(atom) => atom,
            Err(error) => {
                unsafe { (xlib.XCloseDisplay)(display) };
                return Err(error);
            }
        };
        let worker = Self {
            xlib,
            display,
            window,
            clipboard,
            utf8_string,
            targets,
            property,
            text: None,
            owns: false,
        };
        unsafe {
            (worker.xlib.XFlush)(worker.display);
        }
        Ok(worker)
    }

    fn read(&mut self) -> Result<Option<String>, ClipboardError> {
        let owner = unsafe { (self.xlib.XGetSelectionOwner)(self.display, self.clipboard) };
        if owner == 0 {
            return Ok(None);
        }
        if owner == self.window {
            return Ok(self.text.clone());
        }
        unsafe {
            (self.xlib.XDeleteProperty)(self.display, self.window, self.property);
            if (self.xlib.XConvertSelection)(
                self.display,
                self.clipboard,
                self.utf8_string,
                self.property,
                self.window,
                xlib::CurrentTime,
            ) == 0
            {
                return Err(io_error("x11 convert selection request failed"));
            }
            (self.xlib.XFlush)(self.display);
        }
        let deadline = Instant::now() + READ_TIMEOUT;
        loop {
            while unsafe { (self.xlib.XPending)(self.display) } > 0 {
                let mut event: XEvent = unsafe { std::mem::zeroed() };
                unsafe {
                    (self.xlib.XNextEvent)(self.display, &mut event);
                }
                let any = xlib::XAnyEvent::from(&event);
                match any.type_ {
                    xlib::SelectionNotify => {
                        let notify = xlib::XSelectionEvent::from(&event);
                        return self.read_selection(&notify);
                    }
                    xlib::SelectionRequest => {
                        let request = xlib::XSelectionRequestEvent::from(&event);
                        self.serve_request(&request);
                    }
                    xlib::SelectionClear => {
                        let clear = xlib::XSelectionClearEvent::from(&event);
                        if clear.selection == self.clipboard && clear.window == self.window {
                            self.owns = false;
                            self.text = None;
                        }
                    }
                    _ => {}
                }
            }
            if Instant::now() >= deadline {
                return Err(io_error("x11 selection notify timeout"));
            }
            thread::sleep(WORKER_POLL);
        }
    }

    fn read_selection(
        &mut self,
        notify: &xlib::XSelectionEvent,
    ) -> Result<Option<String>, ClipboardError> {
        if notify.property == 0 {
            return Ok(None);
        }
        let mut actual_type: xlib::Atom = 0;
        let mut actual_format: c_int = 0;
        let mut nitems: c_ulong = 0;
        let mut bytes_after: c_ulong = 0;
        let mut data: *mut c_uchar = ptr::null_mut();
        let long_length = MAX_CLIPBOARD_BYTES.div_ceil(4) as c_long;
        let status = unsafe {
            (self.xlib.XGetWindowProperty)(
                self.display,
                self.window,
                notify.property,
                0,
                long_length,
                xlib::True,
                self.utf8_string,
                &mut actual_type,
                &mut actual_format,
                &mut nitems,
                &mut bytes_after,
                &mut data,
            )
        };
        if status != c_int::from(xlib::Success) {
            return Err(io_error("x11 clipboard property read failed"));
        }
        let text = if data.is_null() || nitems == 0 {
            String::new()
        } else {
            if bytes_after > 0 || nitems as usize > MAX_CLIPBOARD_BYTES {
                unsafe { (self.xlib.XFree)(data.cast::<c_void>()) };
                return Err(io_error("x11 clipboard text exceeds limit"));
            }
            let bytes = unsafe { std::slice::from_raw_parts(data, nitems as usize) }.to_vec();
            unsafe { (self.xlib.XFree)(data.cast::<c_void>()) };
            if actual_format != 8
                || (actual_type != self.utf8_string && actual_type != xlib::XA_STRING)
            {
                return Err(io_error("x11 clipboard property format unsupported"));
            }
            String::from_utf8(bytes).map_err(|_| io_error("x11 clipboard text is not UTF-8"))?
        };
        unsafe {
            (self.xlib.XFlush)(self.display);
        }
        Ok(Some(text))
    }

    fn write(&mut self, text: &str) -> Result<(), ClipboardError> {
        self.text = Some(text.to_string());
        let ok = unsafe {
            (self.xlib.XSetSelectionOwner)(
                self.display,
                self.clipboard,
                self.window,
                xlib::CurrentTime,
            )
        };
        if ok == 0 {
            return Err(unavailable("x11 set selection owner failed"));
        }
        unsafe {
            (self.xlib.XFlush)(self.display);
            (self.xlib.XSync)(self.display, 0);
        }
        let owner = unsafe { (self.xlib.XGetSelectionOwner)(self.display, self.clipboard) };
        if owner != self.window {
            return Err(unavailable("x11 clipboard ownership not acquired"));
        }
        self.owns = true;
        Ok(())
    }

    fn pump_events(&mut self) {
        while unsafe { (self.xlib.XPending)(self.display) } > 0 {
            let mut event: XEvent = unsafe { std::mem::zeroed() };
            unsafe {
                (self.xlib.XNextEvent)(self.display, &mut event);
            }
            let any = xlib::XAnyEvent::from(&event);
            match any.type_ {
                xlib::SelectionRequest => {
                    let request = xlib::XSelectionRequestEvent::from(&event);
                    self.serve_request(&request);
                }
                xlib::SelectionClear => {
                    let clear = xlib::XSelectionClearEvent::from(&event);
                    if clear.selection == self.clipboard && clear.window == self.window {
                        self.owns = false;
                        self.text = None;
                    }
                }
                _ => {}
            }
        }
    }

    fn serve_request(&mut self, request: &xlib::XSelectionRequestEvent) {
        let property = if request.property == 0 {
            request.target
        } else {
            request.property
        };
        let mut reply = xlib::XSelectionEvent {
            type_: xlib::SelectionNotify,
            serial: 0,
            send_event: xlib::True,
            display: self.display,
            requestor: request.requestor,
            selection: request.selection,
            target: request.target,
            property: 0,
            time: request.time,
        };
        if request.selection == self.clipboard {
            if request.target == self.utf8_string {
                if let Some(text) = self.text.as_deref()
                    && let Ok(length) = c_int::try_from(text.len())
                {
                    unsafe {
                        (self.xlib.XChangeProperty)(
                            self.display,
                            request.requestor,
                            property,
                            self.utf8_string,
                            8,
                            xlib::PropModeReplace,
                            text.as_ptr(),
                            length,
                        );
                    }
                    reply.property = property;
                }
            } else if request.target == self.targets {
                let atoms: [xlib::Atom; 2] = [self.targets, self.utf8_string];
                unsafe {
                    (self.xlib.XChangeProperty)(
                        self.display,
                        request.requestor,
                        property,
                        xlib::XA_ATOM,
                        32,
                        xlib::PropModeReplace,
                        atoms.as_ptr().cast::<c_uchar>(),
                        2,
                    );
                }
                reply.property = property;
            }
        }
        let mut event = XEvent::from(&reply);
        unsafe {
            (self.xlib.XSendEvent)(
                self.display,
                request.requestor,
                xlib::False,
                xlib::NoEventMask,
                &mut event,
            );
            (self.xlib.XFlush)(self.display);
        }
    }

    fn shutdown(&mut self) {
        if self.owns {
            unsafe {
                (self.xlib.XSetSelectionOwner)(self.display, self.clipboard, 0, xlib::CurrentTime);
                (self.xlib.XFlush)(self.display);
            }
        }
        unsafe {
            (self.xlib.XDestroyWindow)(self.display, self.window);
            (self.xlib.XCloseDisplay)(self.display);
        }
    }
}

fn fail_command(command: Command, error: ClipboardError) {
    match command {
        Command::Read(reply) => {
            let _ = reply.send(Err(error));
        }
        Command::Write(_, reply) => {
            let _ = reply.send(Err(error));
        }
        Command::Shutdown => {}
    }
}

fn worker_loop(rx: Receiver<Command>) {
    let mut worker = match Worker::open() {
        Ok(worker) => worker,
        Err(error) => {
            while let Ok(command) = rx.recv() {
                let shutdown = matches!(command, Command::Shutdown);
                fail_command(command, error.clone());
                if shutdown {
                    break;
                }
            }
            return;
        }
    };
    loop {
        match rx.recv_timeout(WORKER_POLL) {
            Ok(Command::Shutdown) => break,
            Ok(Command::Read(reply)) => {
                let result = worker.read();
                let _ = reply.send(result);
            }
            Ok(Command::Write(text, reply)) => {
                let result = worker.write(&text);
                let _ = reply.send(result);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        worker.pump_events();
    }
    worker.shutdown();
}
