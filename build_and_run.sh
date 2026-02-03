#!/bin/bash
cd "C:\Users\矢野　誠太郎\Programing\kakou"

echo "🔨 Building..."
maturin develop --release

echo ""
echo "🚀 Running simulation..."
.venv\Scripts\python.exe python\simulate_visualizer.py --voltage 30 --capacitance 0.1

echo ""
echo "Done!"
