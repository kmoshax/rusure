use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs, NvsDefault};

// Keeps the old project name on purpose: renaming it would lose the saved calibration.
const NAMESPACE: &str = "rassam";

const ALL_KEYS: [&str; 19] = [
    "trim0", "trim1", "fwd0", "fwd1", "hand0", "hand1", "ldown", "lup", "scl0", "scl1", "ay0", "ak", "l1", "l2", "l3", "vdraw", "hz", "band", "dith",
];

/// Calibration kept in NVS as integers: most values in tenths, arm scales in thousandths.
pub struct Settings(EspNvs<NvsDefault>);

impl Settings {
    pub fn open(partition: EspDefaultNvsPartition) -> anyhow::Result<Self> {
        Ok(Self(EspNvs::new(partition, NAMESPACE, true)?))
    }

    pub fn int(&self, key: &str) -> Option<i32> {
        self.0.get_i32(key).ok().flatten()
    }

    pub fn tenths(&self, key: &str) -> Option<f32> {
        self.int(key).map(|v| v as f32 / 10.0)
    }

    pub fn thousandths(&self, key: &str) -> Option<f32> {
        self.int(key).map(|v| v as f32 / 1000.0)
    }

    pub fn put_int(&mut self, key: &str, value: i32) -> Result<(), String> {
        self.0.set_i32(key, value).map_err(|e| e.to_string())
    }

    pub fn put_tenths(&mut self, key: &str, value: f32) -> Result<(), String> {
        self.put_int(key, (value * 10.0).round() as i32)
    }

    pub fn put_thousandths(&mut self, key: &str, value: f32) -> Result<(), String> {
        self.put_int(key, (value * 1000.0).round() as i32)
    }

    pub fn remove_all(&mut self) {
        for key in ALL_KEYS {
            let _ = self.0.remove(key);
        }
    }
}
