use objc2::rc::Retained;
use objc2_foundation::{NSOperatingSystemVersion, NSProcessInfo, NSString};
use objc2_health_kit::{HKObjectType, HKQuantityType, HKSampleType, HKUnit};
use protocol::{CATEGORY_TYPES, IosVersion, QUANTITY_TYPES, WORKOUT_TYPE};

const KNOWN: &str = "a type this system has";

// HealthKit ends the app when it asks for a type that is newer than the system.
fn exists(since: IosVersion) -> bool {
    NSProcessInfo::processInfo().isOperatingSystemAtLeastVersion(NSOperatingSystemVersion {
        majorVersion: since.major.into(),
        minorVersion: since.minor.into(),
        patchVersion: 0,
    })
}

pub fn quantity_types() -> impl Iterator<Item = (&'static str, Retained<HKQuantityType>, Retained<HKUnit>)> {
    QUANTITY_TYPES.iter().filter(|kind| exists(kind.since)).map(|kind| {
        let (identifier, unit) = (NSString::from_str(kind.identifier), NSString::from_str(kind.unit));
        let quantity = unsafe { HKObjectType::quantityTypeForIdentifier(&identifier) }.expect(KNOWN);
        (kind.identifier, quantity, unsafe { HKUnit::unitFromString(&unit) })
    })
}

pub fn sample_types() -> impl Iterator<Item = (&'static str, Retained<HKSampleType>)> {
    let categories = CATEGORY_TYPES.iter().filter(|kind| exists(kind.since)).map(|kind| {
        let identifier = NSString::from_str(kind.identifier);
        let category = unsafe { HKObjectType::categoryTypeForIdentifier(&identifier) }.expect(KNOWN);
        (kind.identifier, Retained::into_super(category))
    });
    let workouts = Retained::into_super(unsafe { HKObjectType::workoutType() });
    categories.chain([(WORKOUT_TYPE, workouts)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog() {
        for (identifier, kind, unit) in quantity_types() {
            assert!(unsafe { kind.isCompatibleWithUnit(&unit) }, "{identifier}");
        }
        assert!(sample_types().count() > 1);
    }
}
