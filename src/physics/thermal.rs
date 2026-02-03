use uom::si::f64::{
    ElectricCurrent, ElectricalResistance, ElectricalResistivity, Energy, Mass, SpecificHeatCapacity, ThermodynamicTemperature, Time
};
use uom::si::thermodynamic_temperature::kelvin;
use uom::si::electrical_resistance::ohm;
use uom::si::electrical_resistivity::ohm_meter;
use uom::si::electric_current::ampere;
use uom::si::energy::joule;
use uom::si::time::second;

/// ジュール熱による温度上昇を計算する
/// Q = I^2 * R * dt
/// dT = Q / (m * c)
pub fn calculate_temperature_rise(
    current: ElectricCurrent,
    resistance: ElectricalResistance,
    mass: Mass,
    specific_heat: SpecificHeatCapacity,
    dt: Time,
) -> (uom::si::f64::TemperatureInterval, Energy) {
    let i = current.get::<ampere>();
    let r = resistance.get::<ohm>();
    let t_step = dt.get::<second>();

    // 発生熱量 (J)
    let heat_joule = i * i * r * t_step;

    let m = mass.get::<uom::si::mass::kilogram>();
    let c = specific_heat.get::<uom::si::specific_heat_capacity::joule_per_kilogram_kelvin>();

    // 温度上昇 (K)
    let delta_t = heat_joule / (m * c);

    (
        uom::si::f64::TemperatureInterval::new::<uom::si::temperature_interval::kelvin>(delta_t),
        Energy::new::<joule>(heat_joule)
    )
}

/// 温度依存の抵抗値を計算する
/// R(T) = R_ref * (1 + alpha * (T - T_ref))
/// ここでは簡易的に、抵抗率の変化として計算し、形状係数 (L/A) は一定とする。
/// あるいは、基準抵抗値 R0 からのスケーリングを行う。
///
/// R(T) = R0 * (rho(T) / rho0)
/// rho(T) = rho0 * (1 + alpha * (T - T0))
/// よって R(T) = R0 * (1 + alpha * (T - T0))
pub fn calculate_resistance_at_temp(
    base_resistance: ElectricalResistance,
    base_temp: ThermodynamicTemperature,
    current_temp: ThermodynamicTemperature,
    temp_coeff: f64, // 温度係数 (1/K) 例: 銅 0.00393, アルミ 0.00429
) -> ElectricalResistance {
    let r0 = base_resistance.get::<ohm>();
    let t0 = base_temp.get::<kelvin>();
    let t = current_temp.get::<kelvin>();

    let r_new = r0 * (1.0 + temp_coeff * (t - t0));

    ElectricalResistance::new::<ohm>(r_new)
}

/// 抵抗率から抵抗値を計算する (形状固定)
/// R = rho * Length / Area
/// ここでは、基準抵抗率と現在の抵抗率の比を使って計算するヘルパー
pub fn update_resistance(
    base_resistance: ElectricalResistance,
    base_resistivity: ElectricalResistivity,
    current_resistivity: ElectricalResistivity,
) -> ElectricalResistance {
    let r0 = base_resistance.get::<ohm>();
    let rho0 = base_resistivity.get::<ohm_meter>();
    let rho = current_resistivity.get::<ohm_meter>();

    if rho0 == 0.0 { return base_resistance; }

    let r = r0 * (rho / rho0);
    ElectricalResistance::new::<ohm>(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use uom::si::electric_current::ampere;
    use uom::si::electrical_resistance::ohm;
    use uom::si::mass::kilogram;
    use uom::si::specific_heat_capacity::joule_per_kilogram_kelvin;
    use uom::si::time::second;
    use uom::si::thermodynamic_temperature::kelvin;
    use uom::si::electrical_resistivity::ohm_meter;
    use uom::si::energy::joule;

    #[test]
    fn test_temperature_rise_basic() {
        let current = ElectricCurrent::new::<ampere>(10.0);
        let resistance = ElectricalResistance::new::<ohm>(0.1);
        let mass = Mass::new::<kilogram>(1.0);
        let specific_heat = SpecificHeatCapacity::new::<joule_per_kilogram_kelvin>(1000.0);
        let dt = Time::new::<second>(1.0);

        let (temp_rise, heat) = calculate_temperature_rise(
            current, resistance, mass, specific_heat, dt
        );

        // Q = I^2 * R * dt = 10^2 * 0.1 * 1 = 10 J
        let expected_heat = 10.0;
        assert!((heat.get::<joule>() - expected_heat).abs() < 1e-9);

        // dT = Q / (m * c) = 10 / (1 * 1000) = 0.01 K
        let expected_temp_rise = 0.01;
        assert!((temp_rise.get::<uom::si::temperature_interval::kelvin>() - expected_temp_rise).abs() < 1e-9);
    }

    #[test]
    fn test_temperature_rise_zero_current() {
        let current = ElectricCurrent::new::<ampere>(0.0);
        let resistance = ElectricalResistance::new::<ohm>(0.1);
        let mass = Mass::new::<kilogram>(1.0);
        let specific_heat = SpecificHeatCapacity::new::<joule_per_kilogram_kelvin>(1000.0);
        let dt = Time::new::<second>(1.0);

        let (temp_rise, heat) = calculate_temperature_rise(
            current, resistance, mass, specific_heat, dt
        );

        assert_eq!(heat.get::<joule>(), 0.0);
        assert_eq!(temp_rise.get::<uom::si::temperature_interval::kelvin>(), 0.0);
    }

    #[test]
    fn test_temperature_rise_high_current() {
        let current = ElectricCurrent::new::<ampere>(1000.0);
        let resistance = ElectricalResistance::new::<ohm>(0.01);
        let mass = Mass::new::<kilogram>(0.1);
        let specific_heat = SpecificHeatCapacity::new::<joule_per_kilogram_kelvin>(900.0);
        let dt = Time::new::<second>(0.001);

        let (temp_rise, heat) = calculate_temperature_rise(
            current, resistance, mass, specific_heat, dt
        );

        // Q = 1000^2 * 0.01 * 0.001 = 10 J
        assert!((heat.get::<joule>() - 10.0).abs() < 1e-6);

        // dT = 10 / (0.1 * 900) = 0.111... K
        let expected_temp_rise = 10.0 / (0.1 * 900.0);
        assert!((temp_rise.get::<uom::si::temperature_interval::kelvin>() - expected_temp_rise).abs() < 1e-6);
    }

    #[test]
    fn test_calculate_resistance_at_temp_increase() {
        let base_r = ElectricalResistance::new::<ohm>(1.0);
        let base_temp = ThermodynamicTemperature::new::<kelvin>(293.15); // 20°C
        let current_temp = ThermodynamicTemperature::new::<kelvin>(373.15); // 100°C
        let alpha = 0.00393; // 銅

        let r_new = calculate_resistance_at_temp(base_r, base_temp, current_temp, alpha);

        // R = R0 * (1 + alpha * dT)
        let dt = 373.15 - 293.15; // 80 K
        let expected = 1.0 * (1.0 + 0.00393 * dt);
        assert!((r_new.get::<ohm>() - expected).abs() < 1e-9);
        assert!(r_new.get::<ohm>() > base_r.get::<ohm>()); // 温度上昇で抵抗増加
    }

    #[test]
    fn test_calculate_resistance_at_temp_decrease() {
        let base_r = ElectricalResistance::new::<ohm>(1.0);
        let base_temp = ThermodynamicTemperature::new::<kelvin>(293.15);
        let current_temp = ThermodynamicTemperature::new::<kelvin>(273.15); // 0°C
        let alpha = 0.00393;

        let r_new = calculate_resistance_at_temp(base_r, base_temp, current_temp, alpha);

        // 温度低下で抵抗減少
        assert!(r_new.get::<ohm>() < base_r.get::<ohm>());
    }

    #[test]
    fn test_calculate_resistance_at_temp_no_change() {
        let base_r = ElectricalResistance::new::<ohm>(1.0);
        let base_temp = ThermodynamicTemperature::new::<kelvin>(293.15);
        let alpha = 0.00393;

        let r_new = calculate_resistance_at_temp(base_r, base_temp, base_temp, alpha);

        // 温度変化なしなら抵抗も変化なし
        assert!((r_new.get::<ohm>() - base_r.get::<ohm>()).abs() < 1e-9);
    }

    #[test]
    fn test_update_resistance_proportional() {
        let base_r = ElectricalResistance::new::<ohm>(1.0);
        let base_rho = ElectricalResistivity::new::<ohm_meter>(1.68e-8);
        let current_rho = ElectricalResistivity::new::<ohm_meter>(2.0e-8);

        let r_new = update_resistance(base_r, base_rho, current_rho);

        // R = R0 * (rho / rho0)
        let expected = 1.0 * (2.0e-8 / 1.68e-8);
        assert!((r_new.get::<ohm>() - expected).abs() < 1e-9);
    }

    #[test]
    fn test_update_resistance_zero_base_resistivity() {
        let base_r = ElectricalResistance::new::<ohm>(1.0);
        let base_rho = ElectricalResistivity::new::<ohm_meter>(0.0);
        let current_rho = ElectricalResistivity::new::<ohm_meter>(2.0e-8);

        let r_new = update_resistance(base_r, base_rho, current_rho);

        // ゼロ除算回避、元の値を返す
        assert_eq!(r_new.get::<ohm>(), base_r.get::<ohm>());
    }

    #[test]
    fn test_thermal_energy_conservation() {
        // エネルギー保存の確認
        let current = ElectricCurrent::new::<ampere>(50.0);
        let resistance = ElectricalResistance::new::<ohm>(0.05);
        let mass = Mass::new::<kilogram>(0.5);
        let specific_heat = SpecificHeatCapacity::new::<joule_per_kilogram_kelvin>(385.0);
        let dt = Time::new::<second>(0.01);

        let (temp_rise, heat) = calculate_temperature_rise(
            current, resistance, mass, specific_heat, dt
        );

        // 発生熱量と温度上昇の整合性
        let heat_from_temp = mass.get::<kilogram>() * specific_heat.get::<joule_per_kilogram_kelvin>() 
                            * temp_rise.get::<uom::si::temperature_interval::kelvin>();
        assert!((heat_from_temp - heat.get::<joule>()).abs() < 1e-6);
    }
}

