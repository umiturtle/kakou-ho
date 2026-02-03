#!/usr/bin/env python3
"""
Rust テスト結果の可視化スクリプト

Rustのテストを実行し、結果をJSON形式で収集してグラフ化します。
"""

import json
import subprocess
import sys
from pathlib import Path
from typing import Any
from datetime import datetime

import numpy as np
import matplotlib.pyplot as plt
import matplotlib.patches as mpatches


def run_tests() -> str:
    """Rustテストを実行して出力を取得"""
    print("🧪 Running Rust tests...")
    result = subprocess.run(
        ["cargo", "test", "--lib", "--", "--nocapture"],
        capture_output=True,
        text=True,
        cwd=Path(__file__).parent.parent
    )

    if result.returncode != 0:
        print("❌ Tests failed!")
        print(result.stderr)
        sys.exit(1)

    return result.stdout + result.stderr


def parse_test_output(output: str) -> dict[str, Any]:
    """テスト出力をパースして統計情報を抽出"""
    lines = output.split('\n')

    test_results = {
        'passed': 0,
        'failed': 0,
        'tests': [],
        'by_module': {},
        'timestamp': datetime.now().isoformat(),
    }

    current_test = None

    for line in lines:
        # テスト実行行
        if ' ... ' in line and ('ok' in line or 'FAILED' in line):
            parts = line.split(' ... ')
            if len(parts) >= 2:
                test_name = parts[0].strip()
                status = 'PASSED' if 'ok' in parts[1] else 'FAILED'

                # モジュール名を抽出
                module = '::'.join(test_name.split('::')[:-1]) if '::' in test_name else 'unknown'

                test_info = {
                    'name': test_name,
                    'module': module,
                    'status': status,
                }
                test_results['tests'].append(test_info)

                if status == 'PASSED':
                    test_results['passed'] += 1
                else:
                    test_results['failed'] += 1

                if module not in test_results['by_module']:
                    test_results['by_module'][module] = {'passed': 0, 'failed': 0}

                if status == 'PASSED':
                    test_results['by_module'][module]['passed'] += 1
                else:
                    test_results['by_module'][module]['failed'] += 1

        # 実行時間
        if 'finished in' in line:
            parts = line.split('finished in ')
            if len(parts) >= 2:
                time_str = parts[1].strip()
                test_results['execution_time'] = time_str

        # 総計結果
        if 'test result:' in line:
            test_results['result_line'] = line.strip()

    return test_results


def save_results(results: dict[str, Any], output_file: str = 'test_results.json') -> None:
    """テスト結果をJSON形式で保存"""
    output_path = Path(__file__).parent.parent / output_file
    with open(output_path, 'w', encoding='utf-8') as f:
        json.dump(results, f, indent=2, ensure_ascii=False)
    print(f"✅ Test results saved to {output_path}")


def plot_test_results(results: dict[str, Any]) -> None:
    """テスト結果をグラフで可視化"""

    # 全体のパイチャート
    fig = plt.figure(figsize=(16, 12))

    # 1. 全体の成功率（パイチャート）
    ax1 = plt.subplot(2, 3, 1)
    passed = results['passed']
    failed = results['failed']
    total = passed + failed

    colors = ['#2ecc71', '#e74c3c']
    sizes = [passed, failed]
    labels = [f'Passed\n({passed})', f'Failed\n({failed})']

    wedges, texts, autotexts = ax1.pie(
        sizes, labels=labels, colors=colors, autopct='%1.1f%%',
        startangle=90, textprops={'fontsize': 12, 'weight': 'bold'}
    )
    ax1.set_title(f'Overall Test Results\n(Total: {total})', fontsize=14, weight='bold')

    for autotext in autotexts:
        autotext.set_color('white')
        autotext.set_fontsize(12)
        autotext.set_weight('bold')

    # 2. モジュール別の成功率（棒グラフ）
    ax2 = plt.subplot(2, 3, 2)
    modules = sorted(results['by_module'].keys())
    passed_counts = [results['by_module'][m]['passed'] for m in modules]
    failed_counts = [results['by_module'][m]['failed'] for m in modules]

    x = np.arange(len(modules))
    width = 0.35

    bars1 = ax2.bar(x - width/2, passed_counts, width, label='Passed', color='#2ecc71')
    bars2 = ax2.bar(x + width/2, failed_counts, width, label='Failed', color='#e74c3c')

    ax2.set_xlabel('Module', fontsize=11, weight='bold')
    ax2.set_ylabel('Number of Tests', fontsize=11, weight='bold')
    ax2.set_title('Test Results by Module', fontsize=14, weight='bold')
    ax2.set_xticks(x)
    ax2.set_xticklabels([m.split('::')[1] if '::' in m else m for m in modules], rotation=45, ha='right')
    ax2.legend()
    ax2.grid(axis='y', alpha=0.3)

    # 3. モジュール別の成功率（横棒グラフ）
    ax3 = plt.subplot(2, 3, 3)
    success_rates = []
    for m in modules:
        total_m = results['by_module'][m]['passed'] + results['by_module'][m]['failed']
        rate = (results['by_module'][m]['passed'] / total_m * 100) if total_m > 0 else 0
        success_rates.append(rate)

    colors_bar = ['#2ecc71' if rate == 100 else '#f39c12' if rate >= 50 else '#e74c3c'
                  for rate in success_rates]

    bars = ax3.barh(modules, success_rates, color=colors_bar)
    ax3.set_xlabel('Success Rate (%)', fontsize=11, weight='bold')
    ax3.set_title('Success Rate by Module', fontsize=14, weight='bold')
    ax3.set_xlim(0, 105)
    ax3.grid(axis='x', alpha=0.3)

    # 数値をバーに追加
    for i, (bar, rate) in enumerate(zip(bars, success_rates)):
        ax3.text(rate + 1, i, f'{rate:.1f}%', va='center', fontsize=10, weight='bold')

    # 4. テスト数の分布（モジュール別）
    ax4 = plt.subplot(2, 3, 4)
    test_counts = []
    for m in modules:
        count = results['by_module'][m]['passed'] + results['by_module'][m]['failed']
        test_counts.append(count)

    bars = ax4.bar(range(len(modules)), test_counts, color='#3498db')
    ax4.set_xlabel('Module', fontsize=11, weight='bold')
    ax4.set_ylabel('Number of Tests', fontsize=11, weight='bold')
    ax4.set_title('Test Count by Module', fontsize=14, weight='bold')
    ax4.set_xticks(range(len(modules)))
    ax4.set_xticklabels([m.split('::')[1] if '::' in m else m for m in modules], rotation=45, ha='right')
    ax4.grid(axis='y', alpha=0.3)

    # 数値をバーに追加
    for bar, count in zip(bars, test_counts):
        height = bar.get_height()
        ax4.text(bar.get_x() + bar.get_width()/2., height,
                f'{int(count)}', ha='center', va='bottom', fontsize=10, weight='bold')

    # 5. テスト結果の統計情報（テーブル）
    ax5 = plt.subplot(2, 3, 5)
    ax5.axis('off')

    stats_text = f"""
TEST EXECUTION SUMMARY

Total Tests:       {total}
Passed:            {passed} ✅
Failed:            {failed} ❌
Success Rate:      {passed/total*100:.2f}%

Execution Time:    {results.get('execution_time', 'N/A')}
Timestamp:         {results['timestamp']}

Test Modules:      {len(modules)}

    """

    ax5.text(0.1, 0.5, stats_text, fontsize=11, verticalalignment='center',
            family='monospace', bbox=dict(boxstyle='round', facecolor='wheat', alpha=0.5))

    # 6. モジュール詳細（テーブル）
    ax6 = plt.subplot(2, 3, 6)
    ax6.axis('off')

    # テーブルデータ
    table_data = []
    table_data.append(['Module', 'Passed', 'Failed', 'Total', 'Rate'])

    for m in sorted(modules):
        p = results['by_module'][m]['passed']
        f = results['by_module'][m]['failed']
        t = p + f
        rate = f'{p/t*100:.1f}%' if t > 0 else 'N/A'
        short_name = m.split('::')[-1] if '::' in m else m
        table_data.append([short_name, str(p), str(f), str(t), rate])

    table = ax6.table(cellText=table_data, cellLoc='center', loc='center',
                     colWidths=[0.25, 0.15, 0.15, 0.15, 0.15])
    table.auto_set_font_size(False)
    table.set_fontsize(10)
    table.scale(1, 2)

    # ヘッダー行を強調
    for i in range(len(table_data[0])):
        table[(0, i)].set_facecolor('#3498db')
        table[(0, i)].set_text_props(weight='bold', color='white')

    # 行をカラーリング
    for i in range(1, len(table_data)):
        for j in range(len(table_data[0])):
            if table_data[i][1] != table_data[i][2]:  # FailedがZeroでない場合
                table[(i, j)].set_facecolor('#ffcccc')
            else:
                table[(i, j)].set_facecolor('#ccffcc')

    ax6.set_title('Test Results by Module (Detailed)', fontsize=14, weight='bold', pad=20)

    # 全体のタイトル
    fig.suptitle('🧪 Rust Test Results Analysis', fontsize=18, weight='bold', y=0.98)

    plt.tight_layout(rect=[0, 0, 1, 0.96])

    # グラフを保存
    output_path = Path(__file__).parent.parent / 'data' / 'test_results.png'
    output_path.parent.mkdir(parents=True, exist_ok=True)
    plt.savefig(output_path, dpi=150, bbox_inches='tight')
    print(f"✅ Test visualization saved to {output_path}")

    plt.show()


def print_summary(results: dict[str, Any]) -> None:
    """テスト結果のサマリーを表示"""
    print("\n" + "="*60)
    print("TEST RESULTS SUMMARY".center(60))
    print("="*60)

    total = results['passed'] + results['failed']
    print(f"\n📊 Total Tests: {total}")
    print(f"✅ Passed: {results['passed']}")
    print(f"❌ Failed: {results['failed']}")
    print(f"📈 Success Rate: {results['passed']/total*100:.2f}%")

    if results.get('execution_time'):
        print(f"⏱️  Execution Time: {results['execution_time']}")

    print(f"\n📋 Test Modules ({len(results['by_module'])}):")
    for module in sorted(results['by_module'].keys()):
        p = results['by_module'][module]['passed']
        f = results['by_module'][module]['failed']
        t = p + f
        rate = f"{p/t*100:.1f}%" if t > 0 else "N/A"
        status = "✅" if f == 0 else "⚠️ " if p >= f else "❌"
        print(f"  {status} {module:<40} {p:3}/{t:3} ({rate})")

    print("\n" + "="*60 + "\n")


def main() -> None:
    """メイン処理"""
    print("🚀 Starting Rust Test Result Analysis...\n")

    # テストを実行
    output = run_tests()

    # 結果をパース
    results = parse_test_output(output)

    # サマリーを表示
    print_summary(results)

    # 結果をJSON形式で保存
    save_results(results)

    # グラフで可視化
    print("📈 Generating visualizations...")
    plot_test_results(results)

    print("✨ All done!")


if __name__ == '__main__':
    main()
