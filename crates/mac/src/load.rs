use std::path::Path;

use protocol::{Load, Usage};

use crate::Mac;

impl Mac {
    pub(crate) fn load(&mut self) -> Option<Load> {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.disks.refresh(true);
        let disk = self.disks.iter().find(|disk| disk.mount_point() == Path::new("/"))?;
        let total = disk.total_space();
        Some(Load {
            cpu_percent: self.system.global_cpu_usage().round().clamp(0.0, 100.0) as u8,
            memory: Usage { used: self.system.used_memory(), total: self.system.total_memory() },
            disk: Usage { used: total.saturating_sub(disk.available_space()), total },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_mac() {
        let Load { memory, disk, .. } = Mac::new().unwrap().load().unwrap();
        for Usage { used, total } in [memory, disk] {
            assert!(0 < used && used < total, "{used} of {total}");
        }
    }
}
