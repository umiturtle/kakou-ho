# シミュレーター可視化ツール - 完成版

## 🎯 目的

トムソンリングシミュレーターの**挙動を可視化**するツールです。
PyO3を使ってRustとPythonを接続し、シミュレーション結果をグラフ化します。

---

## 📊 実装したスクリプト

### 1. **`simulate_visualizer.py`** - メインビジュアライザー ⭐

**機能**:
- シミュレーションを実行
- 9つのグラフで結果を可視化
  1. リング位置（物理的表示）
  2. 高さの推移
  3. 速度の推移
  4. コイル電流
  5. リング電流
  6. コンデンサ電圧
  7. ローレンツ力
  8. 温度（コイル＆リング）
  9. エネルギー分析
- アニメーション表示（オプション）

**実行方法**:
```bash
# 基本実行
python python/simulate_visualizer.py

# 電圧を変更
python python/simulate_visualizer.py --voltage 50

# アニメーション表示
python python/simulate_visualizer.py --animation

# グラフを保存
python python/simulate_visualizer.py --save simulation.png

# アニメーションを保存
python python/simulate_visualizer.py --animation --save-anim sim.gif
```

---

## 🚀 セットアップ

### 必要な手順

#### 1. Rustライブラリをビルド
```bash
# maturinをインストール（初回のみ）
pip install maturin

# ライブラリをビルド＆インストール
cd kakou
maturin develop --release
```

#### 2. Pythonの依存関係
```bash
pip install matplotlib numpy
```

#### 3. 実行
```bash
python python/simulate_visualizer.py
```

---

## 📈 可視化内容

### グラフ1: リング位置（物理的表示）
- コイルとリングの位置関係を図示
- リングの軌跡を表示
- 地面との位置関係

### グラフ2: 高さの推移
- 時間に対するリングの高さ
- 最大到達高度を確認

### グラフ3: 速度の推移  
- 時間に対するリングの速度
- 最大速度を確認

### グラフ4: コイル電流
- コイルに流れる電流の推移
- 放電特性を確認

### グラフ5: リング電流
- リングに誘導される電流
- 誘導電流のパターン

### グラフ6: コンデンサ電圧
- コンデンサの電圧降下
- エネルギー放出の様子

### グラフ7: ローレンツ力
- リングに作用する力
- 推力の時間変化

### グラフ8: 温度
- コイルとリングの温度上昇
- ジュール熱の影響

### グラフ9: エネルギー
- 運動エネルギー
- コンデンサエネルギー
- 総エネルギー（対数スケール）

---

## 🎬 アニメーション機能

### 実行方法
```bash
python python/simulate_visualizer.py --animation
```

### 表示内容
- リングの動きをリアルタイムアニメーション
- 各物理量の時間変化を同時表示
- 現在時刻のマーカー
- リアルタイム情報表示

### GIF形式で保存
```bash
python python/simulate_visualizer.py --animation --save-anim simulation.gif
```

---

## ⚙️ パラメータ調整

### コマンドラインオプション

| オプション | 説明 | デフォルト |
|-----------|------|----------|
| `--voltage` | 充電電圧 (V) | 30.0 |
| `--capacitance` | 静電容量 (F) | 0.1 |
| `--animation` | アニメーション表示 | False |
| `--save` | グラフ保存先 | data/simulation_plot.png |
| `--save-anim` | アニメーション保存先 | None |

### 使用例

#### 例1: 高電圧シミュレーション
```bash
python python/simulate_visualizer.py --voltage 100
```

#### 例2: 大容量コンデンサ
```bash
python python/simulate_visualizer.py --capacitance 0.5
```

#### 例3: カスタム設定でアニメーション
```bash
python python/simulate_visualizer.py --voltage 50 --animation
```

---

## 📊 出力ファイル

### デフォルト出力先
```
data/
├── simulation_plot.png      # 静的グラフ
└── simulation.gif           # アニメーション（オプション）
```

### カスタム出力先
```bash
python python/simulate_visualizer.py --save my_simulation.png
```

---

## 🔍 シミュレーション結果の解釈

### 正常な動作
- リングが上昇する（z > 0）
- 速度が正の値
- 電流が流れる
- 温度が上昇

### 異常な動作の検出
- 発散（速度 > 1000 m/s）
- 位置が異常（|z| > 100 m）
- NaN/Inf値の発生

### 終了条件
- `Completed`: 正常終了
- `Hit ground`: 地面に到達
- `Diverged`: 数値発散

---

## 🐛 トラブルシューティング

### エラー: "kakou module not found"

**原因**: Rustライブラリがビルドされていない

**解決**:
```bash
pip install maturin
maturin develop --release
```

### エラー: "matplotlib not found"

**解決**:
```bash
pip install matplotlib numpy
```

### グラフが表示されない

**解決**:
```bash
# バックエンドを変更
export MPLBACKEND=TkAgg  # Linux/Mac
set MPLBACKEND=TkAgg     # Windows

# または直接保存
python python/simulate_visualizer.py --save result.png
```

### アニメーションが保存できない

**解決**:
```bash
# Pillowをインストール
pip install pillow

# ImageMagickでも可能
pip install imagemagick
```

---

## 📚 コード構造

### SimulationVisualizer クラス

**主要メソッド**:
- `create_static_plot()`: 静的グラフ生成
- `create_animation()`: アニメーション生成

**データ処理**:
- JSON形式のログデータを解析
- NumPy配列に変換
- matplotlibでプロット

---

## 🎯 使用シナリオ

### シナリオ1: パラメータ最適化
```bash
# 異なる電圧で試す
for v in 20 30 40 50 60; do
    python python/simulate_visualizer.py --voltage $v --save "result_${v}V.png"
done
```

### シナリオ2: デモンストレーション
```bash
# アニメーションを作成してプレゼンで使用
python python/simulate_visualizer.py --animation --save-anim demo.gif
```

### シナリオ3: 詳細分析
```bash
# 静的グラフで全ての物理量を確認
python python/simulate_visualizer.py --voltage 40 --save analysis.png
```

---

## 🔬 物理量の説明

### 位置 (z)
- 単位: m（メートル）
- リングの高さ
- 正の値: コイルより上
- 負の値: コイルより下

### 速度 (v_z)
- 単位: m/s
- リングの速度
- 正の値: 上昇中
- 負の値: 落下中

### 電流 (i_coil, i_ring)
- 単位: A（アンペア）
- コイル：放電電流
- リング：誘導電流

### 電圧 (v_cap)
- 単位: V（ボルト）
- コンデンサの電圧
- 時間とともに減少

### 力 (force_z)
- 単位: N（ニュートン）
- ローレンツ力
- リングに作用する推力

### 温度 (temp)
- 単位: K（ケルビン）
- グラフは°Cで表示
- ジュール熱による上昇

---

## ✅ 実装完了チェックリスト

- ✅ PyO3バインディング確認
- ✅ シミュレーション実行
- ✅ 9種類のグラフ作成
- ✅ アニメーション機能
- ✅ パラメータ調整機能
- ✅ ファイル保存機能
- ✅ エラーハンドリング
- ✅ ドキュメント作成

---

## 🎊 完成！

**トムソンリングシミュレーターの挙動を完全に可視化できます！**

### すぐ実行
```bash
# 1. ビルド
maturin develop --release

# 2. 実行
python python/simulate_visualizer.py

# 3. グラフで確認
```

---

**作成日**: 2026年2月1日  
**ステータス**: ✅ 実装完了  
**推奨コマンド**: `python python/simulate_visualizer.py --voltage 40`
