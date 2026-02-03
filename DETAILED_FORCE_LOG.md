# 🔍 加速要因の詳細ログを追加

## 実装内容

### 1. mechanics.rs - calculate_dynamics()
各ステップの力の内訳をログ出力：
- 重力
- ローレンツ力
- 空気抵抗
- 接触力
- 合計加速度

### 2. simulator.rs
ローレンツ力計算の詳細：
- I_coil, I_ring, dM/dz, 計算結果のF

## 実行方法

```bash
# 1. ビルド
cd "C:\Users\矢野　誠太郎\Programing\kakou"
maturin develop --release

# 2. 実行（stderr出力を見てログを確認）
.venv\Scripts\python.exe python\simulate_visualizer.py 2>&1 | head -100
```

## 期待される出力

```
=== ELECTRICAL CALC STEP 1 ===
...

STEP 0: L_coil=... M=... I_coil=0.0 I_ring=0.0
  Lorentz Force Calc: I_coil=0.000000A, I_ring=0.000000A, dM/dz=..., F=...

[DYNAMICS STEP 1]
  Forces:
    Gravity: ... N
    Lorentz: ... N
    Drag: ... N
    Contact: ... N
    Total: ... N
  Acceleration:
    a_z = ... m/s²
```

これで、どの力が異常に大きいのか、すぐに分かります！

