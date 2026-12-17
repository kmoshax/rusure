use esp_idf_svc::hal::gpio::{Gpio12, Gpio13, Gpio27};
use esp_idf_svc::hal::ledc::{config::TimerConfig, LedcDriver, LedcTimerDriver, Resolution, LEDC, TIMER0};
use esp_idf_svc::hal::prelude::*;

use crate::state::SERVO_COUNT;

pub const DEFAULT_HZ: f32 = 50.0;
pub const MIN_HZ: f32 = 50.0;
pub const MAX_HZ: f32 = 250.0;
const MIN_PULSE_US: f32 = 500.0;
const PULSE_SPAN_US: f32 = 2000.0;
const MAX_ANGLE: f32 = 180.0;

/// The three servos on LEDC: arm A, arm B, lift. Duty 0 = no pulse = servo limp.
pub struct Servos {
    _timer: LedcTimerDriver<'static, TIMER0>,
    channels: [LedcDriver<'static>; SERVO_COUNT],
    hz: f32,
    max_duty: f32,
}

impl Servos {
    pub fn new(ledc: LEDC, arm_a: Gpio13, arm_b: Gpio12, lift: Gpio27, hz: f32) -> anyhow::Result<Self> {
        let timer = LedcTimerDriver::new(ledc.timer0, &TimerConfig::new().frequency((hz as u32).Hz()).resolution(Resolution::Bits14))?;
        let mut channels = [
            LedcDriver::new(ledc.channel0, &timer, arm_a)?,
            LedcDriver::new(ledc.channel1, &timer, arm_b)?,
            LedcDriver::new(ledc.channel2, &timer, lift)?,
        ];
        for channel in channels.iter_mut() {
            channel.set_duty(0)?;
        }
        let max_duty = channels[0].get_max_duty() as f32;
        Ok(Self { _timer: timer, channels, hz, max_duty })
    }

    /// Drives only servo `index`; the others go limp.
    pub fn drive_one(&mut self, index: usize, degrees: f32) {
        for (i, channel) in self.channels.iter_mut().enumerate() {
            let duty = if i == index { duty_for(degrees, self.hz, self.max_duty) } else { 0 };
            let _ = channel.set_duty(duty);
        }
    }

    /// `None` lets every servo go limp.
    pub fn drive(&mut self, angles: Option<[f32; SERVO_COUNT]>) {
        for (i, channel) in self.channels.iter_mut().enumerate() {
            let duty = angles.map_or(0, |a| duty_for(a[i], self.hz, self.max_duty));
            let _ = channel.set_duty(duty);
        }
    }
}

fn duty_for(degrees: f32, hz: f32, max_duty: f32) -> u32 {
    let pulse_us = MIN_PULSE_US + degrees.clamp(0.0, MAX_ANGLE) / MAX_ANGLE * PULSE_SPAN_US;
    (pulse_us * hz / 1e6 * max_duty).round() as u32
}
