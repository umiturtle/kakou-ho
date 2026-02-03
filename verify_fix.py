#!/usr/bin/env python3
"""修正の数学的検証"""

print("=" * 70)
print("修正前後の行列式と結合係数の数学的検証")
print("=" * 70)

# 修正前
print("\n【修正前】")
L_coil_before = 1e-4
L_ring = 1e-7
M_before = 1e-4

det_before = L_coil_before * L_ring - M_before**2
k_before = M_before / (L_coil_before * L_ring)**0.5 if L_coil_before * L_ring > 0 else float('inf')

print(f"L_coil = {L_coil_before} H")
print(f"L_ring = {L_ring} H")
print(f"M = {M_before} H")
print(f"det = {L_coil_before}×{L_ring} - {M_before}² = {det_before}")
print(f"k = {M_before} / √({L_coil_before}×{L_ring}) = {k_before}")
print(f"状態: det < 0 ❌, k > 1 ❌ → 【不安定】")

# 修正後（第1段階）
print("\n【修正後 - 第1段階】")
L_coil_mid = 1e-2
M_mid = 1e-5

det_mid = L_coil_mid * L_ring - M_mid**2
k_mid = M_mid / (L_coil_mid * L_ring)**0.5

print(f"L_coil = {L_coil_mid} H")
print(f"L_ring = {L_ring} H")
print(f"M = {M_mid} H")
print(f"det = {L_coil_mid}×{L_ring} - {M_mid}² = {det_mid}")
print(f"k = {M_mid} / √({L_coil_mid}×{L_ring}) = {k_mid}")
print(f"状態: det > 0 ✓, k < 1 ✓ → 【改善】")

# 修正後（最終段階）
print("\n【修正後 - 最終段階 (今回追加)】")
L_coil_final = 1e-2
M_final = 1e-6

det_final = L_coil_final * L_ring - M_final**2
k_final = M_final / (L_coil_final * L_ring)**0.5

print(f"L_coil = {L_coil_final} H")
print(f"L_ring = {L_ring} H")
print(f"M = {M_final} H")
print(f"det = {L_coil_final}×{L_ring} - {M_final}² = {det_final}")
print(f"k = {M_final} / √({L_coil_final}×{L_ring}) = {k_final}")
print(f"状態: det > 0 ✓✓, k << 1 ✓✓ → 【極めて安定】")

# 時間スケールの検証
print("\n" + "=" * 70)
print("シミュレーション時間スケール")
print("=" * 70)

dt = 1e-6  # 1 µs
durations = [0.01, 0.001, 0.0001]
for duration in durations:
    steps = duration / dt
    print(f"Duration: {duration*1e6:.1f} µs ({duration*1e3:.3f} ms) → {steps:.0f} steps")

print("\n推奨: 100 µs（100 steps）- 誤差蓄積が最小")

print("\n" + "=" * 70)
