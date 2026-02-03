use serde::Serialize;
use crate::model::specs::State;
use uom::si::length::meter;
use uom::si::velocity::meter_per_second;
use uom::si::time::second;
use uom::si::electric_current::ampere;
use uom::si::electric_potential::volt;
use uom::si::thermodynamic_temperature::kelvin;
use uom::si::force::newton;
use uom::si::angle::degree;

#[derive(Serialize, Clone)]
pub struct LogEntry {
    pub time: f64,
    pub z: f64,
    pub v_z: f64,
    pub theta_x: f64, // 傾き (deg)
    pub current_coil: f64,
    pub current_ring: f64,
    pub voltage_cap: f64,
    pub temp_coil: f64,
    pub temp_ring: f64,
    pub force_z: f64,
}

pub struct SimulationLogger {
    entries: Vec<LogEntry>,
    downsample_factor: usize, // 何ステップごとにログを取るか
    step_count: usize,
}

impl SimulationLogger {
    pub fn new(downsample_factor: usize) -> Self {
        Self {
            entries: Vec::with_capacity(10000),
            downsample_factor,
            step_count: 0,
        }
    }

    pub fn log(&mut self, state: &State) {
        if self.step_count % self.downsample_factor == 0 {
            self.entries.push(LogEntry {
                time: state.t.get::<second>(),
                z: state.z.z.get::<meter>(),
                v_z: state.v.z.get::<meter_per_second>(),
                theta_x: state.theta.x.get::<degree>(),
                current_coil: state.current_coil.get::<ampere>(),
                current_ring: state.current_ring.get::<ampere>(),
                voltage_cap: state.voltage_cap.get::<volt>(),
                temp_coil: state.temp_coil.get::<kelvin>(),
                temp_ring: state.temp_ring.get::<kelvin>(),
                force_z: state.generated_force_z.get::<newton>(),
            });
        }
        self.step_count += 1;
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(&self.entries).unwrap_or_else(|_| "[]".to_string())
    }
}
