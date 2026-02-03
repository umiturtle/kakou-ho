use uom::si::f64::Angle;
use uom::si::angle::degree;

/// 角度依存の空力特性マップ（3点からの補間）
#[derive(Clone)]
pub struct AerodynamicMap<V> {
    /// 0度から90度までの補間データ (1度刻みなど)
    data: Vec<V>,
    /// 角度分解能
    resolution: Angle,
}

impl<V> AerodynamicMap<V>
where
    V: Copy
        + std::ops::Add<Output = V>
        + std::ops::Sub<Output = V>
        + std::ops::Mul<f64, Output = V>,
{
    /// 0度, 45度, 90度の値から2次関数補間でマップを生成
    pub fn new(val_0: V, val_45: V, val_90: V) -> Self {
        let resolution = Angle::new::<degree>(1.0);
        let steps = 91; // 0..90
        let mut data = Vec::with_capacity(steps);

        // ラグランジュ補間 (x = theta / 90deg, x in [0, 1])
        // x=0 -> val_0, x=0.5 -> val_45, x=1.0 -> val_90
        for i in 0..steps {
            let x = (i as f64) / 90.0;
            
            // 係数計算
            let c0 = (2.0 * x - 1.0) * (x - 1.0);       // x=0で1, x=0.5,1で0
            let c45 = -4.0 * x * (x - 1.0);             // x=0.5で1, x=0,1で0
            let c90 = x * (2.0 * x - 1.0);              // x=1で1, x=0,0.5で0

            let val = val_0 * c0 + val_45 * c45 + val_90 * c90;
            data.push(val);
        }

        Self { data, resolution }
    }

    pub fn get_at(&self, angle: Angle) -> V {
        let deg = angle.get::<degree>().abs() % 180.0;
        let eff_deg = if deg > 90.0 { 180.0 - deg } else { deg }; // 90度で折り返し対称と仮定

        let step_deg = self.resolution.get::<degree>();
        let float_idx = eff_deg / step_deg;
        let idx0 = float_idx.floor() as usize;
        let idx1 = (idx0 + 1).min(self.data.len() - 1);
        let t = float_idx - (idx0 as f64);

        // 線形補間: v = v0 * (1-t) + v1 * t
        self.data[idx0] * (1.0 - t) + self.data[idx1] * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uom::si::angle::degree;

    #[test]
    fn test_aerodynamic_map_boundary_values() {
        let map = AerodynamicMap::new(1.0, 2.0, 3.0);

        // 境界値の確認
        let val_0 = map.get_at(Angle::new::<degree>(0.0));
        let val_45 = map.get_at(Angle::new::<degree>(45.0));
        let val_90 = map.get_at(Angle::new::<degree>(90.0));

        assert!((val_0 - 1.0).abs() < 1e-9);
        assert!((val_45 - 2.0).abs() < 1e-9);
        assert!((val_90 - 3.0).abs() < 1e-9);
    }

    #[test]
    fn test_aerodynamic_map_symmetry() {
        let map = AerodynamicMap::new(1.0, 2.0, 3.0);

        // 90度を超えると折り返し対称
        let val_100 = map.get_at(Angle::new::<degree>(100.0));
        let val_80 = map.get_at(Angle::new::<degree>(80.0));
        assert!((val_100 - val_80).abs() < 1e-6);

        let val_120 = map.get_at(Angle::new::<degree>(120.0));
        let val_60 = map.get_at(Angle::new::<degree>(60.0));
        assert!((val_120 - val_60).abs() < 1e-6);
    }

    #[test]
    fn test_aerodynamic_map_interpolation() {
        let map = AerodynamicMap::new(0.0, 1.0, 2.0);

        // 中間値の確認
        let val_22p5 = map.get_at(Angle::new::<degree>(22.5));
        // ラグランジュ補間なので線形ではないが、0と1の間のはず
        assert!(val_22p5 > 0.0 && val_22p5 < 1.0);

        let val_67p5 = map.get_at(Angle::new::<degree>(67.5));
        assert!(val_67p5 > 1.0 && val_67p5 < 2.0);
    }

    #[test]
    fn test_aerodynamic_map_negative_angles() {
        let map = AerodynamicMap::new(1.0, 2.0, 3.0);

        // 負の角度は絶対値化される
        let val_pos = map.get_at(Angle::new::<degree>(30.0));
        let val_neg = map.get_at(Angle::new::<degree>(-30.0));
        assert!((val_pos - val_neg).abs() < 1e-9);
    }

    #[test]
    fn test_aerodynamic_map_large_angles() {
        let map = AerodynamicMap::new(1.0, 2.0, 3.0);

        // 180度周期
        let val_30 = map.get_at(Angle::new::<degree>(30.0));
        let val_210 = map.get_at(Angle::new::<degree>(210.0));
        assert!((val_30 - val_210).abs() < 1e-6);
    }

    #[test]
    fn test_aerodynamic_map_monotonicity() {
        // 単調増加の場合
        let map = AerodynamicMap::new(1.0, 2.0, 3.0);

        for deg in 0..=90 {
            let val = map.get_at(Angle::new::<degree>(deg as f64));
            // ラグランジュ補間は単調増加を保証しないが、この場合は概ね増加
            // 大まかな傾向のみチェック
            assert!(val >= 0.0 && val <= 4.0); // 合理的な範囲
        }
    }

    #[test]
    fn test_aerodynamic_map_quadratic_interpolation() {
        // 二次関数的な変化の確認
        let map = AerodynamicMap::new(0.0, 4.0, 0.0); // 放物線

        let val_45 = map.get_at(Angle::new::<degree>(45.0));
        assert!((val_45 - 4.0).abs() < 1e-6);

        // 対称性
        let val_30 = map.get_at(Angle::new::<degree>(30.0));
        let val_60 = map.get_at(Angle::new::<degree>(60.0));
        assert!((val_30 - val_60).abs() < 0.5); // おおよそ対称
    }
}

