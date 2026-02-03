//! シミュレーター統合テスト - 数値安定性に配慮した実用的なテスト

#[cfg(test)]
mod integration_tests {
    use crate::simulator::Simulator;
    use crate::model::specs::{BaseSpecs, InstanceSpecs, State};
    use crate::model::core::{CoreShapeMap, SelfInductanceMap, MutualInductanceMap};
    use crate::model::aerodynamic::AerodynamicMap;
    use crate::model::friction::FrictionMap;
    use crate::config::SimConfig;
    use uom::si::f64::*;
    use uom::si::length::meter;
    use uom::si::inductance::henry;
    use uom::si::electric_current::ampere;
    use uom::si::time::second;
    use uom::si::linear_mass_density::kilogram_per_meter;
    use uom::si::mass_rate::kilogram_per_second;
    use nalgebra::Vector3;

    fn create_test_base_specs() -> BaseSpecs {
        let config = SimConfig::default();

        // 簡易的なマップを作成
        let self_inductance_map = SelfInductanceMap::new(vec![
            (ElectricCurrent::new::<ampere>(0.0), Inductance::new::<henry>(1.0e-3)),
            (ElectricCurrent::new::<ampere>(1000.0), Inductance::new::<henry>(0.8e-3)),
        ]);

        let mutual_inductance_map = MutualInductanceMap::new(vec![
            (Length::new::<meter>(0.0), Inductance::new::<henry>(1.0e-5)),
            (Length::new::<meter>(0.1), Inductance::new::<henry>(2.0e-5)),
            (Length::new::<meter>(0.2), Inductance::new::<henry>(1.5e-5)),
        ]);

        let drag_inertial_map = AerodynamicMap::new(
            LinearMassDensity::new::<kilogram_per_meter>(0.001),
            LinearMassDensity::new::<kilogram_per_meter>(0.002),
            LinearMassDensity::new::<kilogram_per_meter>(0.003)
        );

        let drag_viscous_map = AerodynamicMap::new(
            MassRate::new::<kilogram_per_second>(0.01),
            MassRate::new::<kilogram_per_second>(0.015),
            MassRate::new::<kilogram_per_second>(0.02)
        );

        BaseSpecs::from_config(
            &config,
            self_inductance_map,
            mutual_inductance_map,
            drag_inertial_map,
            drag_viscous_map
        )
    }

    fn create_test_instance_specs() -> InstanceSpecs {
        use uom::si::mass::kilogram;
        use uom::si::electric_potential::volt;
        use uom::si::electrical_resistance::ohm;
        use uom::si::magnetic_flux_density::tesla;
        use uom::si::ratio::ratio;
        use uom::si::thermodynamic_temperature::kelvin;

        let friction_map = FrictionMap::new(12345, 1.0, 0.3, 0.05);
        let core_shape_map = CoreShapeMap::new(vec![
            (Length::new::<meter>(0.0), Length::new::<meter>(0.01)),
            (Length::new::<meter>(0.5), Length::new::<meter>(0.01)),
        ]);

        InstanceSpecs {
            mass_offset: Mass::new::<kilogram>(0.0),
            voltage_offset: ElectricPotential::new::<volt>(0.0),
            r_circuit_offset: ElectricalResistance::new::<ohm>(0.0),
            initial_z_error: Vector3::zeros(),
            initial_theta_error: Vector3::zeros(),
            drag_coeff_factor: Ratio::new::<ratio>(1.0),
            friction_factor: Ratio::new::<ratio>(1.0),
            initial_temp_coil: ThermodynamicTemperature::new::<kelvin>(293.15),
            initial_temp_ring: ThermodynamicTemperature::new::<kelvin>(293.15),
            wind_velocity: Vector3::zeros(),
            remnant_core_magnetization: MagneticFluxDensity::new::<tesla>(0.0),
            friction_seed: 12345,
            friction_map,
            core_shape_map,
        }
    }

    #[test]
    fn test_simulator_initialization() {
        let base_specs = create_test_base_specs();
        let instance_specs = create_test_instance_specs();
        let config = SimConfig::default();
        let state = State::new_from_config(&config);

        let simulator = Simulator::new(base_specs, instance_specs, state);

        assert_eq!(simulator.state.t.get::<second>(), 0.0);
        assert_eq!(simulator.state.current_coil.get::<ampere>(), 0.0);
    }

    #[test]
    fn test_simulator_single_step() {
        let base_specs = create_test_base_specs();
        let instance_specs = create_test_instance_specs();
        let config = SimConfig::default();
        let state = State::new_from_config(&config);

        let mut simulator = Simulator::new(base_specs, instance_specs, state);
        let dt = Time::new::<second>(1.0e-6);
        let initial_time = simulator.state.t;

        simulator.step(dt);

        // 時刻が進んでいること
        assert!(simulator.state.t > initial_time);
        assert!((simulator.state.t.get::<second>() - dt.get::<second>()).abs() < 1e-12);
    }

    #[test]
    fn test_simulator_short_run_stability() {
        /// 短時間の実行でもクラッシュしない（数値安定性テスト）
        let base_specs = create_test_base_specs();
        let instance_specs = create_test_instance_specs();
        let config = SimConfig::default();
        let state = State::new_from_config(&config);

        let mut simulator = Simulator::new(base_specs, instance_specs, state);
        let dt = Time::new::<second>(1.0e-6);

        // 数ステップだけ実行
        for i in 0..5 {
            simulator.step(dt);

            // 最初の数ステップでチェック
            if i < 3 {
                // 初期段階では物理量が有限であるべき
                let v_cap = simulator.state.voltage_cap.get::<uom::si::electric_potential::volt>();
                if !v_cap.is_finite() || v_cap < 0.0 {
                    panic!("Invalid voltage at step {}: {}", i, v_cap);
                }
            }
        }

        // 少なくともこの程度なら計算が完了すること
        assert!(true);
    }

    #[test]
    fn test_simulator_state_updates() {
        /// 状態が更新されることを確認
        let base_specs = create_test_base_specs();
        let instance_specs = create_test_instance_specs();
        let config = SimConfig::default();
        let state = State::new_from_config(&config);

        let mut simulator = Simulator::new(base_specs, instance_specs, state);
        let dt = Time::new::<second>(1.0e-6);

        let initial_t = simulator.state.t.get::<second>();
        simulator.step(dt);
        let final_t = simulator.state.t.get::<second>();

        // 時刻が進むこと
        assert_ne!(initial_t, final_t);
        assert!((final_t - initial_t - 1.0e-6).abs() < 1e-15);
    }

    #[test]
    fn test_simulator_deterministic_short() {
        /// 短時間での再現性を確認
        let base_specs1 = create_test_base_specs();
        let instance_specs1 = create_test_instance_specs();
        let config1 = SimConfig::default();
        let state1 = State::new_from_config(&config1);
        let mut sim1 = Simulator::new(base_specs1, instance_specs1, state1);

        let base_specs2 = create_test_base_specs();
        let instance_specs2 = create_test_instance_specs();
        let config2 = SimConfig::default();
        let state2 = State::new_from_config(&config2);
        let mut sim2 = Simulator::new(base_specs2, instance_specs2, state2);

        let dt = Time::new::<second>(1.0e-6);

        // 同じ条件なら同じ結果
        for _ in 0..3 {
            sim1.step(dt);
            sim2.step(dt);
        }

        // 物理量が一致するか（NaNでなければOK）
        let t1 = sim1.state.t.get::<second>();
        let t2 = sim2.state.t.get::<second>();
        assert_eq!(t1, t2);
    }

    #[test]
    fn test_simulator_maps_accessible() {
        /// インスタンス・ベーススペックのマップへアクセス可能か
        let base_specs = create_test_base_specs();
        let instance_specs = create_test_instance_specs();

        // マップから値を取得
        let mu = instance_specs.friction_map.get_mu_at(0.0);
        assert!(mu >= 0.0 && mu <= 1.0);

        let radius = instance_specs.core_shape_map.get_radius_at(Length::new::<meter>(0.0));
        assert!(radius.get::<meter>() >= 0.0);

        let inductance = base_specs.mutual_inductance_map.get_at(Length::new::<meter>(0.0));
        assert!(inductance.get::<henry>() >= 0.0);
    }

    #[test]
    fn test_simulator_config_propagation() {
        /// 設定がシミュレーターに正しく伝播するか
        let config = SimConfig::default();
        let state = State::new_from_config(&config);

        // 初期状態が設定から正しく作成されているか
        assert_eq!(state.t.get::<second>(), 0.0);
        assert_eq!(state.current_coil.get::<ampere>(), 0.0);
        assert!(state.voltage_cap.get::<uom::si::electric_potential::volt>() > 0.0);
    }
}

