# Python テスト分析スイート

トムソンリングシミュレーターのRustテスト結果を、Python側から可視化・分析するスイートです。

Rust側（Agent）とPython側（User）の両者からテスト結果を確認できるようにデザインされています。

## 📋 スクリプト構成

### 1. `test_analyzer.py` - 高速分析
**目的**: テスト結果の概要をすばやく把握

**機能**:
- テスト全体の成功率（パイチャート）
- モジュール別の成功率（棒グラフ）
- 成功率の詳細ランキング
- 実行時間の取得

**実行**:
```bash
python python/test_analyzer.py
```

**出力**:
- `data/test_results.json` - 構造化データ
- `data/test_results.png` - グラフ

### 2. `test_detailed_analyzer.py` - 詳細分析
**目的**: テストの詳細な結果を分析

**機能**:
- Agent用ダッシュボード（JSON）
- User用レポート（Markdown）
- モジュール別の詳細統計
- テスト名の完全リスト

**実行**:
```bash
python python/test_detailed_analyzer.py
```

**出力**:
- `data/test_detailed_analysis.png` - 詳細グラフ
- `data/test_dashboard.json` - Agent用ダッシュボード
- `data/test_report.md` - User用レポート

### 3. `test_monitor.py` - リアルタイム監視
**目的**: テスト実行をリアルタイムで監視

**機能**:
- テスト進捗の可視化
- 実行時間の測定
- スループットの計算
- 最終レポート生成

**実行**:
```bash
python python/test_monitor.py
```

**出力**:
- `data/test_progress.png` - 進捗グラフ
- `data/test_execution_report.json` - 詳細レポート
- `data/test_final_report.txt` - テキストレポート

### 4. `run_tests.py` - 統合実行スクリプト
**目的**: 全ての分析を一元管理

**実行方法**:

```bash
# 全て実行
python python/run_tests.py --all

# 高速分析のみ
python python/run_tests.py --quick

# 詳細分析のみ
python python/run_tests.py --detailed

# リアルタイム監視のみ
python python/run_tests.py --monitor

# 複合実行
python python/run_tests.py --quick --detailed
```

## 🚀 クイックスタート

### 最初の実行
```bash
# 全ての分析を実行
cd python
python run_tests.py --all
```

### 毎回の実行
```bash
# または短いコマンドで
python python/test_analyzer.py  # 高速版
```

## 📊 出力データ

### グラフ（PNG形式）

#### `test_results.png` - 概要グラフ
- 全体の成功率（パイチャート）
- モジュール別テスト数（棒グラフ）
- モジュール別成功率（横棒グラフ）
- テスト数の分布
- 統計サマリーテーブル
- モジュール詳細テーブル

#### `test_detailed_analysis.png` - 詳細比較
- Agent側からみたモジュール別結果
- User側からみたテスト分布
- 詳細統計テーブル

#### `test_progress.png` - リアルタイム進捗
- テスト実行の時系列推移
- ステータスタイムライン
- 累積成功率の推移
- 実行統計情報

### データファイル（JSON形式）

#### `test_results.json`
```json
{
  "timestamp": "2026-02-01T...",
  "passed": 50,
  "failed": 0,
  "execution_time": "0.01s",
  "by_module": {
    "model::core": {"passed": 5, "failed": 0},
    "physics::electromagnetics": {"passed": 6, "failed": 0},
    ...
  }
}
```

#### `test_dashboard.json` - Agent用
Agent（自動システム）が読み込めるフォーマット

#### `test_execution_report.json` - 実行レポート
詳細な実行時間・スループット情報

### レポートファイル

#### `test_report.md` - User用Markdownレポート
User（人間）が読みやすいMarkdown形式

#### `test_final_report.txt` - テキストレポート
プレーンテキスト形式の最終レポート

## 📈 可視化の詳細

### 1. 成功率の表示
- **🟢 緑**: 100% 成功（完璧）
- **🟡 黄**: 80%～99% 成功（良好）
- **🔴 赤**: 79% 以下（注意必要）

### 2. テスト結果の色分け
- **✅ 緑背景**: 全テスト成功
- **⚠️  黄背景**: 一部失敗
- **❌ 赤背景**: 全テスト失敗

### 3. グラフの見方

#### パイチャート
- 全体的な成功率を一目で把握
- 失敗の割合を確認

#### 棒グラフ
- モジュール間の比較
- 各モジュールの詳細な成功/失敗数

#### 時系列グラフ
- テスト進捗の時間的推移
- 実行速度の変化
- 成功率の推移パターン

## 🔍 使用例

### 例1: 快速チェック
```bash
# テスト実行＆グラフ表示
python python/test_analyzer.py

# グラフを見て全体を把握（30秒）
```

### 例2: 詳細な問題分析
```bash
# 詳細分析実行
python python/test_detailed_analyzer.py

# 出力ファイルで詳しく調査
cat data/test_report.md
```

### 例3: リアルタイム監視
```bash
# テスト実行を監視
python python/test_monitor.py

# 進捗状況をリアルタイムで確認
```

### 例4: 継続的監視
```bash
# 定期的に実行
while true; do
  python python/run_tests.py --quick
  sleep 3600  # 1時間ごと
done
```

## 🤖 Agent側での利用

Agent（CI/CDシステムなど）から利用する場合：

```python
import json
from pathlib import Path

# テスト結果を読み込み
dashboard = json.load(open('data/test_dashboard.json'))

# 条件判定
if dashboard['summary']['failed'] > 0:
    # 失敗時の処理
    send_alert()
elif dashboard['summary']['success_rate'] < 95:
    # 警告時の処理
    send_warning()
else:
    # 成功時の処理
    mark_as_passed()
```

## 👤 User側での利用

User（人間）から利用する場合：

```bash
# 結果をブラウザで確認
open data/test_results.png

# Markdownレポートを確認
cat data/test_report.md | less

# 最終レポートを確認
cat data/test_final_report.txt
```

## 📚 依存関係

```
matplotlib >= 3.5.0
numpy >= 1.20.0
```

## ⚙️ 設定

### テスト並列度の変更
`test_monitor.py` の以下を編集：

```python
["cargo", "test", "--lib", "--", "--test-threads=1"]
#                                             ↑ この値を変更
```

### グラフのスタイル変更
各スクリプトの `plt.style.use()` を変更：

```python
plt.style.use('seaborn')  # → 'ggplot', 'bmh', など
```

## 🐛 トラブルシューティング

### グラフが表示されない
```bash
# バックエンドを変更
export MPLBACKEND=TkAgg
python python/test_analyzer.py
```

### ファイルが見つからないエラー
```bash
# ディレクトリを作成
mkdir -p data
mkdir -p python

# スクリプト位置を確認
ls python/*.py
```

### Cargoコマンドが見つからない
```bash
# 作業ディレクトリを確認
pwd  # kakou/ ディレクトリにいることを確認

# Cargoのパスを設定
export CARGO_HOME=~/.cargo
export PATH=$PATH:$HOME/.cargo/bin
```

## 📝 まとめ

このテスト分析スイートにより：

✅ **Agent側** - 自動的にテスト結果を監視・記録
✅ **User側** - グラフやレポートで直感的に確認
✅ **両者** - 共通のデータ形式で情報共有

により、テスト品質の管理が大幅に効率化されます。

---

**最後のチェック**: 全スクリプトが `data/` ディレクトリに結果を出力し、
Userが見やすいグラフとAgentが読み込めるJSONの両形式で記録されます。
