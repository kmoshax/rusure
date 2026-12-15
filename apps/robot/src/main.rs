//! rusure robot firmware (ESP32): its own Wi-Fi "rusure-setup", the calibration and drawing page at
//! http://192.168.71.1, and drawing with the plot crate one stroke at a time.
//!
//! Wiring: arm A signal GPIO14, arm B GPIO27, lift GPIO13; servo + to 5V/VIN, - to GND.

mod commands;
mod http;
mod motion;
mod ota;
mod query;
mod servo;
mod settings;
mod state;
mod wifi;

use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::prelude::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;

use motion::{Motion, TICK};
use servo::{Servos, DEFAULT_HZ, MAX_HZ, MIN_HZ};
use settings::Settings;
use state::State;

const REPLY_GRACE: Duration = Duration::from_millis(400);

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take()?;
    let sysloop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    let settings = Settings::open(nvs.clone())?;
    let hz = settings.tenths("hz").unwrap_or(DEFAULT_HZ).clamp(MIN_HZ, MAX_HZ);
    let pins = peripherals.pins;
    let mut servos = Servos::new(peripherals.ledc, pins.gpio14, pins.gpio27, pins.gpio13, hz)?;
    let state = Arc::new(Mutex::new(State::new(settings, hz)));
    ota::mark_running_valid();

    let _wifi = wifi::start_access_point(peripherals.modem, sysloop, nvs)?;
    let _server = http::start(&state)?;

    let mut motion = Motion::new();
    let mut next_tick = Instant::now();
    loop {
        {
            let mut st = state.lock().unwrap();
            if st.restart {
                servos.drive(None);
                drop(st);
                sleep(REPLY_GRACE);
                esp_idf_svc::hal::reset::restart();
            }
            let angles = motion.tick(&mut st);
            servos.drive(st.enabled.then_some(angles));
        }
        next_tick += TICK;
        let now = Instant::now();
        if next_tick > now {
            sleep(next_tick - now);
        } else {
            next_tick = now;
        }
    }
}
