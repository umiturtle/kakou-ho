#!/usr/bin/env python3
"""数値安定性修正の確認テスト"""
import kakou
import json

# テスト実行
config = kakou.SimConfig()
config.charging_voltage = 20.0
config.capacitance = 0.01
config.dt = 1.0e-6
config.simulation_duration = 0.0001  # 100 µs

params = kakou.SimParams()

print('🚀 Running test simulation...')
final_dist, max_vel, log_json, reason = kakou.run_simulation(config, params, True)

data = json.loads(log_json)
print(f'✅ Complete!')
print(f'   Exit Reason: {reason}')
print(f'   Final distance: {final_dist:.6f} m')
print(f'   Max velocity: {max_vel:.2f} m/s')
print(f'   Log entries: {len(data)}')

if len(data) > 1:
    print(f'\n✓ 数値安定性OK - 十分なログが取得されました！')
    print(f'   First entry: z={data[0].get("z", 0):.6f}, v_z={data[0].get("v_z", 0):.6f}')
    print(f'   Last entry:  z={data[-1].get("z", 0):.6f}, v_z={data[-1].get("v_z", 0):.6f}')
else:
    print(f'\n✗ 数値不安定 - ログ不足')
    if data:
        print(f'   Entry: {data[0]}')
