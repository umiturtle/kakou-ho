#!/usr/bin/env python3
"""修正が反映されたか確認"""
import kakou

c = kakou.SimConfig()
print(f'✅ Config values:')
print(f'   CAPACITANCE: {c.capacitance} F')
print(f'   CHARGING_VOLTAGE: {c.charging_voltage} V')
print(f'   NOMINAL_CIRCUIT_RESISTANCE: {c.nominal_circuit_resistance} Ω')
print(f'   STRAY_INDUCTANCE: {c.stray_inductance} H')
print(f'   simulation_duration: {c.simulation_duration} s')

if c.capacitance == 0.01 and c.charging_voltage == 20.0:
    print(f'\n✓ 修正が反映されました！')
else:
    print(f'\n✗ 修正が反映されていません')
