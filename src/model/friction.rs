use rand::prelude::*;
use rand_pcg::Pcg64; // 再現性のある乱数生成器

#[derive(Debug, Clone)]
pub struct FrictionMap {
    pub seed: u64,           // 再現用シード
    data: Vec<f64>,          // 摩擦係数の配列 (例: 1mmごとの値)
    resolution: f64,         // 1グリッドあたりの長さ (例: 0.001m)
    offset_z: f64,           // マップの開始位置
}

impl FrictionMap {
    // コンストラクタ: 乱数シードを使って「凸凹道」を作る
    pub fn new(seed: u64, length: f64, base_mu: f64, roughness: f64) -> Self {
        let mut rng = Pcg64::seed_from_u64(seed);
        let resolution = 0.001; // 1mm刻み
        let steps = (length / resolution).ceil() as usize;

        let mut data = Vec::with_capacity(steps);

        // パーリンノイズ的になめらかに変化させる（簡易実装: ランダムウォーク）
        let mut current_mu = base_mu;
        for _ in 0..steps {
            // 直前の値に近い値を出す（急に値が飛ばないようにする）
            let change = rng.gen_range(-roughness..=roughness);
            current_mu = (current_mu + change).max(0.05).min(1.0); // 範囲制限
            data.push(current_mu);
        }

        Self {
            seed,
            data,
            resolution,
            offset_z: 0.0,
        }
    }

    // シミュレーション中に呼ばれる関数
    pub fn get_mu_at(&self, z: f64) -> f64 {
        if self.data.is_empty() { return 0.1; } // データがない場合のフォールバック
        if z < 0.0 { return self.data[0]; }

        let index_f = z / self.resolution;
        let idx = index_f.floor() as usize;

        if idx >= self.data.len() - 1 {
            return *self.data.last().unwrap_or(&0.2);
        }

        // 線形補間 (Linear Interpolation) で滑らかに取得
        let t = index_f - idx as f64;
        let mu1 = self.data[idx];
        let mu2 = self.data[idx + 1];

        mu1 * (1.0 - t) + mu2 * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_friction_map_reproducibility() {
        let seed = 12345;
        let map1 = FrictionMap::new(seed, 1.0, 0.3, 0.05);
        let map2 = FrictionMap::new(seed, 1.0, 0.3, 0.05);

        // 同じシードなら同じ値
        for i in 0..100 {
            let z = i as f64 * 0.01;
            assert_eq!(map1.get_mu_at(z), map2.get_mu_at(z));
        }
    }

    #[test]
    fn test_friction_map_different_seeds() {
        let map1 = FrictionMap::new(111, 1.0, 0.3, 0.05);
        let map2 = FrictionMap::new(222, 1.0, 0.3, 0.05);

        // 異なるシードなら異なる値（高確率）
        let mut diff_count = 0;
        for i in 0..100 {
            let z = i as f64 * 0.01;
            if (map1.get_mu_at(z) - map2.get_mu_at(z)).abs() > 1e-9 {
                diff_count += 1;
            }
        }
        assert!(diff_count > 50); // ほとんど違うはず
    }

    #[test]
    fn test_friction_map_range_limits() {
        let map = FrictionMap::new(42, 1.0, 0.5, 0.2);

        // 値が 0.05 ~ 1.0 の範囲内
        for i in 0..1000 {
            let z = i as f64 * 0.001;
            let mu = map.get_mu_at(z);
            assert!(mu >= 0.05, "mu={} at z={}", mu, z);
            assert!(mu <= 1.0, "mu={} at z={}", mu, z);
        }
    }

    #[test]
    fn test_friction_map_interpolation() {
        let map = FrictionMap::new(99, 1.0, 0.3, 0.01);

        // 離散点の間で線形補間されているか確認
        let mu0 = map.get_mu_at(0.001);
        let mu1 = map.get_mu_at(0.002);
        let mu_mid = map.get_mu_at(0.0015);

        // 線形補間の確認（厳密には (mu0 + mu1) / 2 に近い）
        let expected_mid = (mu0 + mu1) / 2.0;
        assert!((mu_mid - expected_mid).abs() < 0.1);
    }

    #[test]
    fn test_friction_map_boundary_conditions() {
        let map = FrictionMap::new(789, 0.5, 0.3, 0.05);

        // 負の位置では最初の値を返す
        let mu_neg = map.get_mu_at(-0.1);
        assert_eq!(mu_neg, map.data[0]);

        // 範囲外では最後の値を返す
        let mu_far = map.get_mu_at(10.0);
        assert_eq!(mu_far, *map.data.last().unwrap());
    }

    #[test]
    fn test_friction_map_empty_fallback() {
        // 空データの場合のフォールバック
        let mut map = FrictionMap::new(1, 0.0, 0.3, 0.05);
        map.data.clear(); // 強制的に空にする

        assert_eq!(map.get_mu_at(0.5), 0.1); // フォールバック値
    }

    #[test]
    fn test_friction_map_smoothness() {
        let map = FrictionMap::new(555, 1.0, 0.3, 0.02);

        // 連続性の確認（急激な変化がないか）
        let mut prev_mu = map.get_mu_at(0.0);
        for i in 1..1000 {
            let z = i as f64 * 0.001;
            let mu = map.get_mu_at(z);
            let diff = (mu - prev_mu).abs();
            assert!(diff < 0.1, "Too large jump: {} at z={}", diff, z);
            prev_mu = mu;
        }
    }
}

