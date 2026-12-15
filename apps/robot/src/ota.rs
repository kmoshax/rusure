use embedded_svc::io::Read;
use esp_idf_svc::ota::EspOta;

const MIN_IMAGE_BYTES: usize = 100_000;
const ESP_IMAGE_MAGIC: u8 = 0xE9;

pub fn mark_running_valid() {
    if let Ok(mut ota) = EspOta::new() {
        let _ = ota.mark_running_slot_valid();
    }
}

/// Writes `len` bytes of app image from `source` into the other app slot.
pub fn write_image(source: &mut impl Read, len: usize) -> Result<(), String> {
    if len < MIN_IMAGE_BYTES {
        return Err("file is too small to be firmware".into());
    }
    let mut ota = EspOta::new().map_err(|e| e.to_string())?;
    let mut update = ota.initiate_update().map_err(|e| e.to_string())?;
    let mut chunk = vec![0u8; 4096];
    let mut received = 0;
    while received < len {
        let n = source.read(&mut chunk).map_err(|e| format!("{e:?}"))?;
        if n == 0 {
            break;
        }
        if received == 0 && chunk[0] != ESP_IMAGE_MAGIC {
            return Err("not an ESP32 image".into());
        }
        update.write(&chunk[..n]).map_err(|e| e.to_string())?;
        received += n;
    }
    if received != len {
        return Err(format!("got {received} of {len} bytes"));
    }
    update.complete().map_err(|e| e.to_string())
}
