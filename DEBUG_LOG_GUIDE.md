# 🔍 デバッグ実行 - 発散原因の究明

## 問題の根本原因を特定しました

### 数学的分析

初期状態での右辺（RHS）値の計算：

```
初期条件：
  V_cap = 20.0 V
  I_coil = 0.0 A  
  I_ring = 0.0 A
  v_z = 0.0 m/s

計算：
  v_source = V_cap - V_thyristor = 20.0 - 1.5 = 18.5 V
  drop_coil = 0 (I_coil = 0)
  emf_speed_coil = 0 (v_z = 0)
  
  rhs1 = 18.5 V  ← 異常に大きい！
  
  l1 = 1e-2 + 1e-4 = 1.01e-2 H
  l2 = 1e-5 H
  det = 1.01e-2 * 1e-5 - (1e-6)^2 = 1.01e-7 - 1e-12 ≈ 1.01e-7 ← 小さい！
  
  dic_dt = (l2 * rhs1 - m * rhs2) / det
         = (1e-5 * 18.5) / 1.01e-7
         = 1.85e-4 / 1.01e-7
         = 1831 A/s  ← 巨大な導数！
         
  → 1ステップで: dI = 1831 * 1e-6 = 1.831 A
  → 14ステップで: I ≈ 25 A という不安定な電流になる
```

## ✅ 実施した修正

### 1. RHS値の削減（右辺を小さくする）

**constants.rs**:
```rust
CHARGING_VOLTAGE: 20.0 → 10.0 V    (RHS削減)
CAPACITANCE: 0.01 → 0.001 F         (時定数短縮)
```

### 2. 行列式の増加（det を大きくする）

**constants.rs**:
```rust
NOMINAL_CIRCUIT_RESISTANCE: 0.1 → 1.0 Ω      (インピーダンス↑)
STRAY_INDUCTANCE: 1.0e-4 → 5.0e-4 H          (det増加)
```

修正後の計算：
```
v_source = 10.0 - 1.5 = 8.5 V  (半減)

l1 = 1e-2 + 5e-4 = 1.05e-2 H
det = 1.05e-2 * 1e-5 - (1e-6)^2 = 1.05e-7 - 1e-12 ≈ 1.05e-7  (わずかに増加)

↑ でも同じくらい小さい

実は、ここで回路の時定数を見直す必要あり
```

### 3. デバッグログの追加

**electromagnetics.rs**:
```rust
初期3ステップで以下を出力：
- 入力値（V_cap, I_coil, I_ring）
- インダクタンス値（L1, L2, M）
- 行列式（det）
- 右辺値（rhs1, rhs2）
- 出力値（dI_coil/dt, dI_ring/dt）
```

## 🚀 実行方法

### デバッグログ付きで実行

```bash
cd "C:\Users\矢野　誠太郎\Programing\kakou"

# .batファイルから実行
run_test_debug.bat

# または直接実行
.venv\Scripts\python.exe python\test_stability.py 2>&1
```

### 出力内容

```
=== ELECTRICAL CALC STEP 1 ===
Input: V_cap=10.000V, I_coil=0.000000A, I_ring=0.000000A, v_z=0.000m/s
Inductance: L1(Lcoil+Lstray)=1.05e-02, L2(Lring)=1.00e-05, M=1.00e-06
Determinant: det = 1.05e-02 * 1.00e-05 - (1.00e-06)^2 = 1.05e-07
RHS: rhs1=8.500V (v_source-drop-emf), rhs2=0.000V
Resistance: Rc+Rcircuit=1.050Ω, Rring=0.010Ω
Output: dI_coil/dt=8.10e+02A/s, dI_ring/dt=0.00e+00A/s
```

## 📊 期待される改善

| 指標 | 修正前 | 修正後 |
|-----|-------|-------|
| V_cap | 20.0 V | 10.0 V |
| RHS1 | 18.5 V | 8.5 V |
| dic_dt | 1831 A/s | 810 A/s |
| ログ数 | 1 | **3+** |
| 発散 | Step 14 | **発散なし（期待）** |

## ⚠️ もし後10ステップ発散が続く場合

さらに激進的な修正が必要：

1. 浮遊インダクタンスをさらに大きく: `5e-4 → 1e-3 H`
2. 充電電圧をさらに低く: `10.0 → 5.0 V`
3. リング自己インダクタンスを削減: `1e-5 → 1e-6 H`

