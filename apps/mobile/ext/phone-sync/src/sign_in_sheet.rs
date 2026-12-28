use std::cell::RefCell;
use std::sync::mpsc::{Sender, channel};

use block2::RcBlock;
use nsh_core::prelude::*;
use nsh_platform_ios::presenting_controller;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_authentication_services::{
    ASWebAuthenticationPresentationContextProviding, ASWebAuthenticationSession,
};
use objc2_foundation::{NSError, NSObject, NSObjectProtocol, NSString, NSURL};
use objc2_ui_kit::UIWindow;
use protocol::DEVICE_SCHEME;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Retained<UIWindow>]
    struct Anchor;

    unsafe impl NSObjectProtocol for Anchor {}

    unsafe impl ASWebAuthenticationPresentationContextProviding for Anchor {
        #[unsafe(method_id(presentationAnchorForWebAuthenticationSession:))]
        fn anchor(&self, _session: &ASWebAuthenticationSession) -> Retained<UIWindow> {
            self.ivars().clone()
        }
    }
);

type Sheet = (Retained<ASWebAuthenticationSession>, Retained<Anchor>);

thread_local! {
    // The system keeps neither the sheet nor its anchor alive.
    static SHOWN: RefCell<Option<Sheet>> = const { RefCell::new(None) };
}

/// The address the page came back with, or none when the owner closed the sheet.
pub async fn show(address: String) -> Result<Option<String>, String> {
    let (answer, answered) = channel();
    run_on_main_thread(move || start(&address, answer)).await.map_err(|error| error.to_string())??;
    blocking(move || answered.recv())
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

fn start(address: &str, answer: Sender<Option<String>>) -> Result<(), String> {
    let main = MainThreadMarker::new().ok_or("not on the main thread")?;
    let window = presenting_controller(main)
        .and_then(|controller| controller.viewIfLoaded())
        .and_then(|view| view.window())
        .ok_or("no window")?;
    let page = NSURL::URLWithString(&NSString::from_str(address)).ok_or("no address")?;
    let done = RcBlock::new(move |callback: *mut NSURL, _error: *mut NSError| {
        let callback = unsafe { callback.as_ref() }.and_then(NSURL::absoluteString);
        answer.send(callback.map(|address| address.to_string())).ok();
        SHOWN.take();
    });
    // The initializer that replaces it needs iOS 17.4.
    #[allow(deprecated)]
    let session = unsafe {
        ASWebAuthenticationSession::initWithURL_callbackURLScheme_completionHandler(
            ASWebAuthenticationSession::alloc(),
            &page,
            Some(&NSString::from_str(DEVICE_SCHEME)),
            RcBlock::as_ptr(&done),
        )
    };
    let anchor = Anchor::alloc(main).set_ivars(window);
    let anchor: Retained<Anchor> = unsafe { msg_send![super(anchor), init] };
    let started = unsafe {
        session.setPresentationContextProvider(Some(ProtocolObject::from_ref(&*anchor)));
        session.start()
    };
    SHOWN.set(Some((session, anchor)));
    if started { Ok(()) } else { Err("the sign-in page did not open".into()) }
}
