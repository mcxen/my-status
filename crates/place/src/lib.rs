use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_core_location::{
    CLAuthorizationStatus, CLLocation, CLLocationManager, CLLocationManagerDelegate,
    kCLLocationAccuracyThreeKilometers,
};
use objc2_foundation::{NSArray, NSError, NSObject, NSObjectProtocol};
use protocol::Place;

type Moved = Box<dyn Fn(Option<Place>)>;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Moved]
    struct Listener;

    unsafe impl NSObjectProtocol for Listener {}

    unsafe impl CLLocationManagerDelegate for Listener {
        #[unsafe(method(locationManager:didUpdateLocations:))]
        fn updated(&self, _manager: &CLLocationManager, locations: &NSArray<CLLocation>) {
            if let Some(location) = locations.lastObject() {
                let coordinate = unsafe { location.coordinate() };
                (self.ivars())(Some(Place::around(coordinate.latitude, coordinate.longitude)));
            }
        }

        // The last place stays until the phone knows better.
        #[unsafe(method(locationManager:didFailWithError:))]
        fn failed(&self, _manager: &CLLocationManager, error: &NSError) {
            eprintln!("place: error {}", error.code());
        }

        #[unsafe(method(locationManagerDidChangeAuthorization:))]
        fn authorized(&self, manager: &CLLocationManager) {
            match unsafe { manager.authorizationStatus() } {
                CLAuthorizationStatus::NotDetermined => {}
                CLAuthorizationStatus::Denied | CLAuthorizationStatus::Restricted => (self.ivars())(None),
                _ => unsafe {
                    manager.startMonitoringSignificantLocationChanges();
                    manager.requestLocation();
                },
            }
        }
    }
);

thread_local! {
    // The manager does not keep its delegate alive.
    static WATCHING: RefCell<Option<(Retained<CLLocationManager>, Retained<Listener>)>> =
        const { RefCell::new(None) };
}

// Call at every launch: iOS starts the app in the background when the phone has moved.
// CoreLocation answers with the permission first. The listener gets `None` when the owner takes the permission back.
pub fn watch(main: MainThreadMarker, moved: impl Fn(Option<Place>) + 'static) {
    let listener = Listener::alloc(main).set_ivars(Box::new(moved) as Moved);
    let listener: Retained<Listener> = unsafe { msg_send![super(listener), init] };
    let manager = unsafe { CLLocationManager::new() };
    unsafe {
        manager.setDesiredAccuracy(kCLLocationAccuracyThreeKilometers);
        manager.setDelegate(Some(ProtocolObject::from_ref(&*listener)));
    }
    WATCHING.set(Some((manager, listener)));
}

/// Asks for the permission while it is undecided, then reads the place once.
pub fn refresh() {
    WATCHING.with_borrow(|watching| {
        if let Some((manager, _)) = watching {
            unsafe {
                manager.requestAlwaysAuthorization();
                manager.requestLocation();
            }
        }
    });
}
