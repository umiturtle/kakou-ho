#!/usr/bin/env python3
"""
デバッグログ付きシミュレーション実行スクリプト
stderr出力（eprintln!）がコンソールに表示される
"""
import subprocess
import sys

print("=" * 70)
print("Thomson Ring Simulator - Debug Run")
print("=" * 70)
print("\n📊 Running simulation with debug output enabled...")
print("(stderr output will show electrical calculation details)\n")

# Pythonスクリプトをサブプロセスで実行
# stderr を親プロセスに継承させてコンソール出力させる
result = subprocess.run(
    [sys.executable, "python/test_stability.py"],
    cwd=".",
    capture_output=False,  # ← これでstderr/stdoutがコンソールに流れる
)

print("\n" + "=" * 70)
print("Simulation ended")
print("=" * 70)

sys.exit(result.returncode)
