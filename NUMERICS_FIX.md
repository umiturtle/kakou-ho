## 🔧 シミュレーション数値安定性修正

### 問題点（修正前）

1. **行列式が負になっていた**
   - L_coil = 1e-4 H, L_ring = 1e-7 H, M = 1e-4 H
   - det = (1e-4)(1e-7) - (1e-4)² = 1e-11 - 1e-8 ≈ **-1e-8 (負！)**
   - 負の値で除算すると電流が暴発

2. **相互インダクタンスが自己インダクタンスと同等**
   - 物理的にあり得ない（結合係数k > 1 になる）
   - 回路が不安定になる

3. **シミュレーション時間が長すぎた**
   - 10ms のシミュレーションで数値誤差が蓄積
   - 14ステップで速度18636 m/s（光速の1/16000）

4. **電気回路パラメータが極端**
   - 容量: 0.1 F（大きすぎ）
   - 抵抗: 0.01 Ω（小さすぎ）
   - リング抵抗: 0 Ω（無抵抗 → 発散）

### 修正内容

#### 1. インダクタンス値の修正
```rust
// Before:
L_coil = 1e-4 H, M = 1e-4 H  ← 同じ値（危険）

// After:
L_coil = 1e-2 H (10 mH)      ← 実際のコイル値
M = 1e-5 H (10 µH)           ← L_coilの約1/1000（安全）
// det = (1e-2)(1e-7) - (1e-5)² = 1e-9 - 1e-10 = 9e-10 > 0 ✓
```

#### 2. 電気パラメータの修正
```rust
capacitance: 0.1 F  → 0.01 F      （10倍減）
voltage: 30 V       → 20 V         （低下）
resistance: 0.01 Ω → 0.1 Ω        （10倍増）
```

#### 3. リング初期抵抗の修正
```rust
// Before:
resistance_ring: 0.0 Ω  ← 超伝導体？不安定！

// After:
resistance_ring: 0.01 Ω (10 mΩ)  ← アルミの典型値
```

#### 4. シミュレーション時間の短縮
```rust
// Before:
simulation_duration: 0.01 s (10 ms)

// After:
simulation_duration: 0.001 s (1 ms)  ← 誤差蓄積を低減
```

### 実行結果の期待値

**修正前**:
```
⏳ Running simulation...
✅ Simulation complete!
   Exit Reason: Diverged: Velocity too high (18636 m/s) at step 14
   Log Entries: 1  ← ログがほぼない
```

**修正後（予想）**:
```
⏳ Running simulation...
✅ Simulation complete!
   Exit Reason: Completed  OR  Hit ground
   Log Entries: 1000+  ← 多数のログが取得される
```

### 使用方法

```bash
# ビルド
maturin develop --release

# 実行（修正済み）
python python/simulate_visualizer.py --voltage 20

# 出力
# グラフが data/simulation_plot.png に保存される
```

### 物理的妥当性チェック

| パラメータ | 値 | 確認 |
|-----------|-----|------|
| L_coil / L_ring | 100 | ✓ 妥当 |
| M² < L_c × L_r | 1e-10 < 1e-9 | ✓ 行列式 > 0 |
| 結合係数 k = M/√(Lc×Lr) | 0.03 | ✓ k < 1 |

