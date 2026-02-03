use uom::si::f64::{Length, ElectricCurrent, Inductance};

/// 鉄心の形状マップ (z座標 -> 半径)
#[derive(Debug, Clone)]
pub struct CoreShapeMap {
    /// (z位置, 半径) のリスト。zでソートされていること。
    data: Vec<(Length, Length)>,
}

impl CoreShapeMap {
    pub fn new(data: Vec<(Length, Length)>) -> Self {
        Self { data }
    }

    /// 線形補間で半径を取得
    pub fn get_radius_at(&self, z: Length) -> Length {
        if self.data.is_empty() {
            return Length::default();
        }
        // 範囲外は端の値を返す
        if z <= self.data[0].0 {
            return self.data[0].1;
        }
        if z >= self.data.last().unwrap().0 {
            return self.data.last().unwrap().1;
        }

        // 二分探索で区間を探す
        let idx = self.data.partition_point(|(pos, _)| *pos < z);
        if idx == 0 || idx >= self.data.len() {
            return self.data.last().unwrap().1;
        }
        let (z0, r0) = self.data[idx - 1];
        let (z1, r1) = self.data[idx];

        let t = (z - z0) / (z1 - z0);
        r0 + (r1 - r0) * t.value
    }
}

/// 自己インダクタンスマップ (コイル電流 -> L)
/// 磁気飽和により、大電流でLが低下する特性を表現
#[derive(Debug, Clone)]
pub struct SelfInductanceMap {
    data: Vec<(ElectricCurrent, Inductance)>,
}

impl SelfInductanceMap {
    pub fn new(data: Vec<(ElectricCurrent, Inductance)>) -> Self {
        Self { data }
    }

    pub fn get_at(&self, current: ElectricCurrent) -> Inductance {
        let i_abs = current.abs(); // 電流の向きによらず飽和は起きる
        if self.data.is_empty() { return Inductance::default(); }
        
        if i_abs <= self.data[0].0 { return self.data[0].1; }
        if i_abs >= self.data.last().unwrap().0 { return self.data.last().unwrap().1; }

        let idx = self.data.partition_point(|(i, _)| *i < i_abs);
        if idx == 0 || idx >= self.data.len() {
            return self.data.last().unwrap().1;
        }
        let (i0, l0) = self.data[idx - 1];
        let (i1, l1) = self.data[idx];

        let t = (i_abs - i0) / (i1 - i0);
        l0 + (l1 - l0) * t.value
    }
}

/// 相互インダクタンスマップ (リング位置 z -> M)
#[derive(Debug, Clone)]
pub struct MutualInductanceMap {
    data: Vec<(Length, Inductance)>,
}

impl MutualInductanceMap {
    pub fn new(data: Vec<(Length, Inductance)>) -> Self {
        Self { data }
    }

    pub fn get_at(&self, z: Length) -> Inductance {
        if self.data.is_empty() { return Inductance::default(); }
        
        if z <= self.data[0].0 { return self.data[0].1; }
        if z >= self.data.last().unwrap().0 { return self.data.last().unwrap().1; }

        let idx = self.data.partition_point(|(pos, _)| *pos < z);
        if idx == 0 || idx >= self.data.len() {
            return self.data.last().unwrap().1;
        }
        let (z0, m0) = self.data[idx - 1];
        let (z1, m1) = self.data[idx];

        let t = (z - z0) / (z1 - z0);
        m0 + (m1 - m0) * t.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uom::si::length::meter;
    use uom::si::inductance::henry;
    use uom::si::electric_current::ampere;

    #[test]
    fn test_core_shape_map_interpolation() {
        let data = vec![
            (Length::new::<meter>(0.0), Length::new::<meter>(0.01)),
            (Length::new::<meter>(0.1), Length::new::<meter>(0.02)),
            (Length::new::<meter>(0.2), Length::new::<meter>(0.015)),
        ];
        let map = CoreShapeMap::new(data);

        // 境界チェック
        assert_eq!(map.get_radius_at(Length::new::<meter>(0.0)).get::<meter>(), 0.01);
        assert_eq!(map.get_radius_at(Length::new::<meter>(0.2)).get::<meter>(), 0.015);

        // 線形補間チェック (0.05は0.0と0.1の中点)
        let mid = map.get_radius_at(Length::new::<meter>(0.05));
        assert!((mid.get::<meter>() - 0.015).abs() < 1e-9);

        // 範囲外チェック
        assert_eq!(map.get_radius_at(Length::new::<meter>(-0.1)).get::<meter>(), 0.01);
        assert_eq!(map.get_radius_at(Length::new::<meter>(0.3)).get::<meter>(), 0.015);
    }

    #[test]
    fn test_core_shape_map_empty() {
        let map = CoreShapeMap::new(vec![]);
        assert_eq!(map.get_radius_at(Length::new::<meter>(0.0)).get::<meter>(), 0.0);
    }

    #[test]
    fn test_self_inductance_map_saturation() {
        let data = vec![
            (ElectricCurrent::new::<ampere>(0.0), Inductance::new::<henry>(1.0e-3)),
            (ElectricCurrent::new::<ampere>(100.0), Inductance::new::<henry>(0.9e-3)),
            (ElectricCurrent::new::<ampere>(500.0), Inductance::new::<henry>(0.5e-3)),
        ];
        let map = SelfInductanceMap::new(data);

        // 飽和特性の確認（電流増加でインダクタンス減少）
        let l0 = map.get_at(ElectricCurrent::new::<ampere>(0.0));
        let l100 = map.get_at(ElectricCurrent::new::<ampere>(100.0));
        let l500 = map.get_at(ElectricCurrent::new::<ampere>(500.0));

        assert!(l0.get::<henry>() > l100.get::<henry>());
        assert!(l100.get::<henry>() > l500.get::<henry>());

        // 負の電流でも同じ飽和特性
        let l_neg = map.get_at(ElectricCurrent::new::<ampere>(-100.0));
        assert!((l_neg.get::<henry>() - l100.get::<henry>()).abs() < 1e-12);
    }

    #[test]
    fn test_mutual_inductance_map_position_dependence() {
        let data = vec![
            (Length::new::<meter>(0.0), Inductance::new::<henry>(1.0e-5)),
            (Length::new::<meter>(0.05), Inductance::new::<henry>(2.0e-5)),
            (Length::new::<meter>(0.1), Inductance::new::<henry>(1.5e-5)),
        ];
        let map = MutualInductanceMap::new(data);

        // 中点での補間
        let m_mid = map.get_at(Length::new::<meter>(0.025));
        assert!((m_mid.get::<henry>() - 1.5e-5).abs() < 1e-12);

        // 単調性は保証されない（形状依存）
        assert!(map.get_at(Length::new::<meter>(0.05)).get::<henry>() >
                map.get_at(Length::new::<meter>(0.0)).get::<henry>());
    }

    #[test]
    fn test_inductance_maps_boundary_conditions() {
        let data = vec![
            (ElectricCurrent::new::<ampere>(10.0), Inductance::new::<henry>(1.0e-3)),
        ];
        let map = SelfInductanceMap::new(data);

        // 単一データポイントでは常にその値を返す
        assert_eq!(map.get_at(ElectricCurrent::new::<ampere>(0.0)).get::<henry>(), 1.0e-3);
        assert_eq!(map.get_at(ElectricCurrent::new::<ampere>(100.0)).get::<henry>(), 1.0e-3);
    }
}

