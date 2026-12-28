use device::FrontApp;
use objc2_app_kit::{NSRunningApplication, NSWorkspace};
use objc2_foundation::{NSBundle, NSString, ns_string};
use protocol::AppCategory;

use crate::browser;

const LOCK_SCREEN: &str = "com.apple.loginwindow";

pub fn read() -> Option<FrontApp> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    let bundle_id = app.bundleIdentifier()?.to_string();
    (bundle_id != LOCK_SCREEN).then(|| FrontApp {
        category: category(&app),
        host: browser::host(&bundle_id),
        bundle_id,
    })
}

fn category(app: &NSRunningApplication) -> Option<AppCategory> {
    let bundle = NSBundle::bundleWithURL(&*app.bundleURL()?)?;
    let declared = bundle.objectForInfoDictionaryKey(ns_string!("LSApplicationCategoryType"))?;
    let declared = declared.downcast::<NSString>().ok()?.to_string();
    serde_json::from_value(declared.into()).ok()
}
