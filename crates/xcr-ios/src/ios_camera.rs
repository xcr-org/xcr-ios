// ============================================================================================== //
//                          ..::-----::..                                                         //
//                    ..::--=============--::..                     CREDITS (XCR)                 //
//              ..::--=========================--::..               ----------------------------- //
//        ..::--=====================================--::..         PEOPLE * PROGRESS * SECURITY  //
//  ..::--==================-------------==================--::..                                 //
// :==================-------------------------==================:  INTEGRITY                     //
// :==============---------------------------------==============:  INNOVATION                    //
// :==========-----------------------------------------==========:  OPPORTUNITY FOR ALL           //
// :=========--------###---------------------###--------=========:                                //
// :=========-------#####-------------------#####-------=========:  SPDX-License-Identifier:      //
// :=========--------#####-----------------#####--------=========:  Apache-2.0                    //
// :=================#####=================#####=================:  Copyright (c) 2026 Credits    //
// :---------======###############################======---------:                                //
// :---------======###############################======---------:  ----------------------------- //
// :---------=======+++++#####+++++++++#####+++++=======---------:  nllv jpap lqxn dwdn uhlr xbci //
// :---------=============#####=======#####=============---------:  rbcv sxal cupc inxn zczz wjjy //
//  :---------========#########################========---------:   zlpn jdzq tmkj ggpe rxjt bwoe //
//  :---------=========#######################=========---------:   lnlk qsyw sbyw jrpd verh sjhs //
//  :----------=============######+######=============----------:   xgdo xgfu                     //
//   :----------=============###########=============----------:    ----------------------------- //
//    :----------=============#########=============----------:                                   //
//     :-----------============#######============-----------:       VALORES * CONNEXIO * AUCTIO  //
//      :-----------============#####============-----------:                                     //
//        :-----------===========###===========-----------:                                       //
//         :------------==========#==========------------:                                        //
//           :-------------===============-------------:                                          //
//             ::---------------=====---------------::                                            //
//                ::-------------------------------::                                             //
//                   ::-------------------------::                                                //
//                       :::---------------:::                                                    //
//                            :::::::::::                                                         //
// ============================================================================================== //

//! iOS camera for QR scanning: an `AVCaptureSession` with an `AVCaptureVideoDataOutput`. Its
//! default pixel format is bi-planar 4:2:0, and plane 0 is the greyscale (Y) image.
//!
//! All AVFoundation objects are created, run and released on one thread per scan; frames
//! arrive on a private dispatch queue through a small delegate class. Camera permission uses
//! `requestAccessForMediaType:` and the `NSCameraUsageDescription` in `ios/Info.plist`.
//!
//! Compile-checked only: this hasn't run on a device yet.

use std::ffi::{c_char, c_void};
use std::ptr;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, NSObject};
use objc2::{ClassType, DeclaredClass, declare_class, msg_send, msg_send_id, mutability};
use objc2_foundation::NSString;
use xcr_mobile::core::{Camera, CameraEvents, FrameSink, GrayFrame};

use crate::luma::{luma_span, pack_luma};

#[allow(unsafe_code)]
#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {}

#[allow(unsafe_code)]
#[link(name = "CoreMedia", kind = "framework")]
unsafe extern "C" {
    fn CMSampleBufferGetImageBuffer(sbuf: *mut c_void) -> *mut c_void;
}

#[allow(unsafe_code)]
#[link(name = "CoreVideo", kind = "framework")]
unsafe extern "C" {
    fn CVPixelBufferLockBaseAddress(pb: *mut c_void, flags: u64) -> i32;
    fn CVPixelBufferUnlockBaseAddress(pb: *mut c_void, flags: u64) -> i32;
    fn CVPixelBufferIsPlanar(pb: *mut c_void) -> u8;
    fn CVPixelBufferGetPixelFormatType(pb: *mut c_void) -> u32;
    fn CVPixelBufferGetPlaneCount(pb: *mut c_void) -> usize;
    fn CVPixelBufferGetBaseAddressOfPlane(pb: *mut c_void, plane: usize) -> *mut c_void;
    fn CVPixelBufferGetWidthOfPlane(pb: *mut c_void, plane: usize) -> usize;
    fn CVPixelBufferGetHeightOfPlane(pb: *mut c_void, plane: usize) -> usize;
    fn CVPixelBufferGetBytesPerRowOfPlane(pb: *mut c_void, plane: usize) -> usize;
}

#[allow(unsafe_code)]
unsafe extern "C" {
    fn dispatch_queue_create(label: *const c_char, attr: *mut c_void) -> *mut AnyObject;
}

const READ_ONLY: u64 = 1; // kCVPixelBufferLock_ReadOnly
// Bi-planar 4:2:0 with one byte per brightness sample: `'420f'` (full range, what `run` asks
// for) and `'420v'` (video range, the camera's other native format).
const FORMAT_420F: u32 = 0x3432_3066;
const FORMAT_420V: u32 = 0x3432_3076;
const DENIED: &str =
    "Camera access is off. Allow it in Settings › Credits › Camera, then try again.";

pub struct IosCamera {
    stop: Mutex<Option<mpsc::Sender<()>>>,
}

impl IosCamera {
    pub fn new() -> Self {
        Self {
            stop: Mutex::new(None),
        }
    }
}

impl Camera for IosCamera {
    fn start(&self, events: CameraEvents) -> Result<(), String> {
        let (tx, rx) = mpsc::channel();
        if let Some(old) = self.stop.lock().unwrap().replace(tx) {
            let _ = old.send(());
        }
        thread::Builder::new()
            .name("xcr-camera".into())
            .spawn(move || {
                // SAFETY: AVFoundation objects are created, used and released on this thread;
                // the delegate only reads the frames it is handed.
                #[allow(unsafe_code)]
                let res = unsafe { run(&events, &rx) };
                if let Err(msg) = res {
                    (events.error)(msg);
                }
            })
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn stop(&self) {
        if let Some(tx) = self.stop.lock().unwrap().take() {
            let _ = tx.send(());
        }
    }
}

pub struct Ivars {
    sink: FrameSink,
}

declare_class!(
    struct FrameDelegate;

    // SAFETY: NSObject has no subclassing requirements, and this class has no `Drop`.
    unsafe impl ClassType for FrameDelegate {
        type Super = NSObject;
        type Mutability = mutability::InteriorMutable;
        const NAME: &'static str = "XcrQrFrameDelegate";
    }

    impl DeclaredClass for FrameDelegate {
        type Ivars = Ivars;
    }

    // SAFETY: the signature matches
    // `AVCaptureVideoDataOutputSampleBufferDelegate.captureOutput:didOutputSampleBuffer:fromConnection:`.
    unsafe impl FrameDelegate {
        #[method(captureOutput:didOutputSampleBuffer:fromConnection:)]
        fn did_output(&self, _output: *mut AnyObject, buffer: *mut c_void, _conn: *mut AnyObject) {
            // SAFETY: AVFoundation passes a valid sample buffer for the duration of this call;
            // the pixel buffer is locked while its plane is copied.
            #[allow(unsafe_code)]
            let frame = unsafe { y_plane(buffer) };
            if let Some(f) = frame {
                (self.ivars().sink)(f);
            }
        }
    }
);

impl FrameDelegate {
    fn new(sink: FrameSink) -> Retained<Self> {
        let this = Self::alloc().set_ivars(Ivars { sink });
        // SAFETY: plain `-[NSObject init]`.
        #[allow(unsafe_code)]
        unsafe {
            msg_send_id![super(this), init]
        }
    }
}

/// A pixel buffer whose base address is locked for reading. Unlocks when dropped, so every
/// way out of [`y_plane`] (an early return, a panic) releases the lock exactly once.
struct ReadLock(*mut c_void);

impl ReadLock {
    /// # Safety
    /// `pb` must be a live `CVPixelBuffer` for as long as the lock exists.
    #[allow(unsafe_code)]
    unsafe fn new(pb: *mut c_void) -> Option<Self> {
        // kCVReturnSuccess is 0; on any other result the buffer was not locked.
        (unsafe { CVPixelBufferLockBaseAddress(pb, READ_ONLY) } == 0).then_some(Self(pb))
    }
}

impl Drop for ReadLock {
    fn drop(&mut self) {
        // SAFETY: the buffer was locked with these same flags in `new` and is still alive.
        #[allow(unsafe_code)]
        unsafe {
            CVPixelBufferUnlockBaseAddress(self.0, READ_ONLY);
        }
    }
}

/// Copies plane 0 (luma) of the sample buffer. The back camera's buffers are landscape, so
/// the frame is marked to turn 90° for the portrait app.
///
/// # Safety
/// `sample` must be null or a `CMSampleBuffer` that stays valid for the call.
#[allow(unsafe_code)]
unsafe fn y_plane(sample: *mut c_void) -> Option<GrayFrame> {
    if sample.is_null() {
        return None;
    }
    unsafe {
        let pb = CMSampleBufferGetImageBuffer(sample);
        if pb.is_null() || CVPixelBufferIsPlanar(pb) == 0 || CVPixelBufferGetPlaneCount(pb) == 0 {
            return None;
        }
        // Plane 0 is one byte per pixel only in these formats. Anything else (a 10-bit
        // format on a newer camera, say) would be misread, so it is skipped.
        let format = CVPixelBufferGetPixelFormatType(pb);
        if format != FORMAT_420F && format != FORMAT_420V {
            return None;
        }
        // The plane's address and sizes are only meaningful while the buffer is locked.
        let _lock = ReadLock::new(pb)?;
        let base = CVPixelBufferGetBaseAddressOfPlane(pb, 0)
            .cast::<u8>()
            .cast_const();
        let width = CVPixelBufferGetWidthOfPlane(pb, 0);
        let height = CVPixelBufferGetHeightOfPlane(pb, 0);
        let bytes_per_row = CVPixelBufferGetBytesPerRowOfPlane(pb, 0);
        if base.is_null() {
            return None;
        }
        // CoreVideo has no call for a plane's length: a plane is `height` rows of
        // `bytes_per_row` bytes. `luma_span` is the part of that up to the last pixel of the
        // last row, with the arithmetic checked, so the slice never reaches past the plane
        // (and not into the last row's padding either).
        let span = luma_span(width, height, bytes_per_row)?;
        // SAFETY: `base` is non-null and, while `_lock` holds, points at plane 0, which is at
        // least `span` bytes long as explained above. The slice is dropped before the lock.
        let plane = std::slice::from_raw_parts(base, span);
        let data = pack_luma(width, height, bytes_per_row, plane)?;
        Some(GrayFrame {
            width,
            height,
            data: Arc::new(data),
            rotation: 90,
        })
    }
}

fn class(name: &str) -> Result<&'static AnyClass, String> {
    AnyClass::get(name).ok_or_else(|| format!("This iPhone has no {name}."))
}

/// Asks for camera access if needed. `Ok(false)` if the scan was stopped while asking.
#[allow(unsafe_code)]
unsafe fn camera_permission(media: &NSString, stop: &mpsc::Receiver<()>) -> Result<bool, String> {
    let device_cls = class("AVCaptureDevice")?;
    // 0 not asked yet, 1 restricted, 2 denied, 3 allowed.
    let status: isize = unsafe { msg_send![device_cls, authorizationStatusForMediaType: media] };
    match status {
        3 => return Ok(true),
        1 | 2 => return Err(DENIED.into()),
        _ => {}
    }
    let (tx, rx) = mpsc::channel::<bool>();
    let tx = Arc::new(Mutex::new(Some(tx)));
    let block = RcBlock::new(move |granted: Bool| {
        if let Some(tx) = tx.lock().unwrap().take() {
            let _ = tx.send(granted.as_bool());
        }
    });
    unsafe {
        let _: () =
            msg_send![device_cls, requestAccessForMediaType: media, completionHandler: &*block];
    }
    loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(true) => return Ok(true),
            Ok(false) => return Err(DENIED.into()),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Err(DENIED.into()),
        }
        if !matches!(stop.try_recv(), Err(mpsc::TryRecvError::Empty)) {
            return Ok(false);
        }
    }
}

#[allow(unsafe_code)]
unsafe fn run(events: &CameraEvents, stop: &mpsc::Receiver<()>) -> Result<(), String> {
    let media = NSString::from_str("vide"); // AVMediaTypeVideo
    if !unsafe { camera_permission(&media, stop) }? {
        return Ok(());
    }
    let start_err = || String::from("Couldn't start the camera. Try again.");
    unsafe {
        let device: Option<Retained<AnyObject>> =
            msg_send_id![class("AVCaptureDevice")?, defaultDeviceWithMediaType: &*media];
        let device = device.ok_or("This iPhone has no camera.")?;
        let mut err: *mut AnyObject = ptr::null_mut();
        let input: Option<Retained<AnyObject>> = msg_send_id![
            class("AVCaptureDeviceInput")?,
            deviceInputWithDevice: &*device,
            error: &mut err
        ];
        let input = input.ok_or_else(start_err)?;

        let session: Retained<AnyObject> = msg_send_id![class("AVCaptureSession")?, new];
        let preset = NSString::from_str("AVCaptureSessionPreset640x480");
        let can_preset: bool = msg_send![&session, canSetSessionPreset: &*preset];
        if can_preset {
            let _: () = msg_send![&session, setSessionPreset: &*preset];
        }
        let can_input: bool = msg_send![&session, canAddInput: &*input];
        if !can_input {
            return Err(start_err());
        }
        let _: () = msg_send![&session, addInput: &*input];

        let output: Retained<AnyObject> = msg_send_id![class("AVCaptureVideoDataOutput")?, new];
        // Explicitly request full-range bi-planar 4:2:0 ('420f' = 0x34323066 = 875704422) so plane 0
        // is guaranteed to be planar 8-bit luma across all iPhone and iPad camera pipelines.
        let pf_key = NSString::from_str("PixelFormatType");
        let pf_val: Retained<AnyObject> =
            msg_send_id![class("NSNumber")?, numberWithUnsignedInt: 0x3432_3066u32];
        let settings: Retained<AnyObject> = msg_send_id![
            class("NSDictionary")?,
            dictionaryWithObject: &*pf_val,
            forKey: &*pf_key
        ];
        let _: () = msg_send![&output, setVideoSettings: &*settings];
        let _: () = msg_send![&output, setAlwaysDiscardsLateVideoFrames: true];
        let delegate = FrameDelegate::new(Arc::clone(&events.frame));
        let queue = Retained::from_raw(dispatch_queue_create(
            c"org.credits.qr".as_ptr(),
            ptr::null_mut(),
        ))
        .ok_or_else(start_err)?;
        let _: () = msg_send![&output, setSampleBufferDelegate: &*delegate, queue: &*queue];
        let can_output: bool = msg_send![&session, canAddOutput: &*output];
        if !can_output {
            return Err(start_err());
        }
        let _: () = msg_send![&session, addOutput: &*output];

        // Blocks until the camera is running.
        let _: () = msg_send![&session, startRunning];
        let _ = stop.recv();
        let _: () = msg_send![&session, stopRunning];
        let none: *mut AnyObject = ptr::null_mut();
        let _: () = msg_send![&output, setSampleBufferDelegate: none, queue: none];
    }
    Ok(())
}
