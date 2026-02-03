#!/usr/bin/env python3
"""最終テスト - 数値安定性の確認"""
import kakou
import json
import sys

print("\n" + "="*70)
print("最終テスト - 修正されたシミュレーターの動作確認")
print("="*70 + "\n")

# 1. 設定値の確認
print("✓ ステップ1: 設定値の確認")
config = kakou.SimConfig()
print(f"  CAPACITANCE: {config.capacitance} F")
print(f"  CHARGING_VOLTAGE: {config.charging_voltage} V")
print(f"  simulation_duration: {config.simulation_duration} s ({config.simulation_duration*1e6:.0f} µs)")
print(f"  dt: {config.dt} s ({config.dt*1e6:.1f} µs)")
steps_expected = config.simulation_duration / config.dt
print(f"  Expected steps: {steps_expected:.0f}\n")

# 2. シミュレーション実行
print("✓ ステップ2: シミュレーション実行")
params = kakou.SimParams()
final_dist, max_vel, log_json, reason = kakou.run_simulation(config, params, True)
print(f"  Exit Reason: {reason}")
print(f"  Final Distance: {final_dist:.6f} m")
print(f"  Max Velocity: {max_vel:.2f} m/s\n")

# 3. ログデータ分析
print("✓ ステップ3: ログデータ分析")
try:
    data = json.loads(log_json)
    print(f"  Log Entries: {len(data)}")

    if len(data) > 0:
        first = data[0]
        print(f"  First entry:  z={first.get('z', 0):.6f} m, v_z={first.get('v_z', 0):.6f} m/s")
        if len(data) > 1:
            last = data[-1]
            print(f"  Last entry:   z={last.get('z', 0):.6f} m, v_z={last.get('v_z', 0):.6f} m/s")
    print()
except Exception as e:
    print(f"  Error parsing log: {e}\n")

# 4. 判定
print("✓ ステップ4: 結果判定")
success = False

if "Diverged" in reason:
    print(f"  ❌ 数値発散 - {reason}")
    status = "FAILED"
elif len(data) < 10:
    print(f"  ⚠️  ログ不足 ({len(data)} entries)")
    status = "WARNING"
else:
    print(f"  ✅ 成功！ {len(data)} entries のログが正常に取得されました")
    success = True
    status = "PASSED"

print("\n" + "="*70)
print(f"【{status}】 修正の有効性: {'確認済み' if success else '改善必要'}")
print("="*70 + "\n")

sys.exit(0 if success else 1)
