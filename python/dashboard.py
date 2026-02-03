#!/usr/bin/env python3
"""
シンプルなテスト結果ダッシュボード

Rust側とPython側で同時に結果を確認できるダッシュボード
"""

import json
import subprocess
import re
from pathlib import Path
from datetime import datetime
from typing import Any
from collections import defaultdict

import numpy as np
import matplotlib.pyplot as plt
import matplotlib.patches as mpatches


def run_and_parse_tests() -> dict[str, Any]:
    """テストを実行してパース"""

    print("🚀 Running tests...\n")

    result = subprocess.run(
        ["cargo", "test", "--lib", "--", "--nocapture"],
        capture_output=True,
        text=True,
        cwd=Path(__file__).parent.parent,
        timeout=300
    )

    output = result.stdout + result.stderr
    lines = output.split('\n')

    results = {
        'timestamp': datetime.now().isoformat(),
        'tests': [],
        'modules': defaultdict(lambda: {'passed': 0, 'failed': 0, 'tests': []}),
        'total_passed': 0,
        'total_failed': 0,
    }

    # テスト行をパース
    for line in lines:
        if ' ... ' in line and ('ok' in line or 'FAILED' in line):
            match = re.search(r'test (.+?) \.\.\. (ok|FAILED)', line)
            if match:
                test_name = match.group(1)
                status = 'PASSED' if match.group(2) == 'ok' else 'FAILED'

                module = '::'.join(test_name.split('::')[:-1]) if '::' in test_name else 'root'
                test_short = test_name.split('::')[-1]

                test_info = {
                    'name': test_short,
                    'module': module,
                    'status': status,
                }

                results['tests'].append(test_info)
                results['modules'][module]['tests'].append(test_info)

                if status == 'PASSED':
                    results['modules'][module]['passed'] += 1
                    results['total_passed'] += 1
                else:
                    results['modules'][module]['failed'] += 1
                    results['total_failed'] += 1

    return results


def create_dashboard(results: dict[str, Any]) -> None:
    """ダッシュボードを作成"""

    fig = plt.figure(figsize=(18, 12))
    gs = fig.add_gridspec(3, 3, hspace=0.3, wspace=0.3)

    total = results['total_passed'] + results['total_failed']

    # 1. 全体成功率（大きなパイチャート）
    ax1 = fig.add_subplot(gs[0:2, 0])
    sizes = [results['total_passed'], results['total_failed']]
    colors = ['#2ecc71', '#e74c3c']
    labels = [f'Passed\n{results["total_passed"]}', f'Failed\n{results["total_failed"]}']

    wedges, texts, autotexts = ax1.pie(
        sizes, labels=labels, colors=colors, autopct='%1.1f%%',
        startangle=90, textprops={'fontsize': 12, 'weight': 'bold'}
    )
    ax1.set_title('Overall Success Rate', fontsize=14, weight='bold')

    for autotext in autotexts:
        autotext.set_color('white')
        autotext.set_fontsize(12)
        autotext.set_weight('bold')

    # 2. モジュール別成功/失敗
    ax2 = fig.add_subplot(gs[0, 1:])
    modules = sorted(results['modules'].keys())
    passed_counts = [results['modules'][m]['passed'] for m in modules]
    failed_counts = [results['modules'][m]['failed'] for m in modules]

    x = np.arange(len(modules))
    width = 0.35

    bars1 = ax2.bar(x - width/2, passed_counts, width, label='Passed', color='#2ecc71')
    bars2 = ax2.bar(x + width/2, failed_counts, width, label='Failed', color='#e74c3c')

    ax2.set_ylabel('Count')
    ax2.set_title('Tests by Module (Agent View)', fontsize=12, weight='bold')
    ax2.set_xticks(x)
    ax2.set_xticklabels([m.split('::')[-1] if '::' in m else m for m in modules],
                        rotation=45, ha='right', fontsize=9)
    ax2.legend()
    ax2.grid(axis='y', alpha=0.3)

    # 値をバーに追加
    for bars in [bars1, bars2]:
        for bar in bars:
            height = bar.get_height()
            if height > 0:
                ax2.text(bar.get_x() + bar.get_width()/2., height,
                        f'{int(height)}', ha='center', va='bottom', fontsize=9)

    # 3. 成功率ランキング
    ax3 = fig.add_subplot(gs[1, 1:])
    success_rates = []
    module_labels = []

    for m in modules:
        total_m = results['modules'][m]['passed'] + results['modules'][m]['failed']
        rate = results['modules'][m]['passed'] / total_m * 100 if total_m > 0 else 0
        success_rates.append(rate)
        module_labels.append(m.split('::')[-1] if '::' in m else m)

    colors_bar = ['#2ecc71' if rate == 100 else '#f39c12' if rate >= 80 else '#e74c3c'
                  for rate in success_rates]

    bars = ax3.barh(module_labels, success_rates, color=colors_bar)
    ax3.set_xlabel('Success Rate (%)')
    ax3.set_title('Success Rate by Module (User View)', fontsize=12, weight='bold')
    ax3.set_xlim(0, 105)
    ax3.grid(axis='x', alpha=0.3)

    for bar, rate in zip(bars, success_rates):
        ax3.text(rate + 2, bar.get_y() + bar.get_height()/2, f'{rate:.1f}%',
                va='center', fontsize=10, weight='bold')

    # 4. 統計情報テーブル
    ax4 = fig.add_subplot(gs[2, :2])
    ax4.axis('off')

    table_data = []
    table_data.append(['Module', 'Passed', 'Failed', 'Total', 'Rate'])

    for m in modules:
        p = results['modules'][m]['passed']
        f = results['modules'][m]['failed']
        t = p + f
        rate = f"{p/t*100:.1f}%" if t > 0 else "N/A"
        short_m = m.split('::')[-1] if '::' in m else m
        table_data.append([short_m, str(p), str(f), str(t), rate])

    # サマリー行を追加
    table_data.append(['TOTAL', str(results['total_passed']),
                      str(results['total_failed']), str(total),
                      f"{results['total_passed']/total*100:.1f}%"])

    table = ax4.table(cellText=table_data, cellLoc='center', loc='center',
                     colWidths=[0.3, 0.15, 0.15, 0.15, 0.15])
    table.auto_set_font_size(False)
    table.set_fontsize(10)
    table.scale(1, 2.5)

    # ヘッダー行のスタイル
    for i in range(len(table_data[0])):
        table[(0, i)].set_facecolor('#3498db')
        table[(0, i)].set_text_props(weight='bold', color='white')

    # データ行のスタイル
    for i in range(1, len(table_data)-1):
        for j in range(len(table_data[0])):
            if table_data[i][1] != table_data[i][2]:  # 失敗がある場合
                table[(i, j)].set_facecolor('#ffe6e6')
            else:
                table[(i, j)].set_facecolor('#e6ffe6')

    # 合計行のスタイル
    for i in range(len(table_data[0])):
        table[(len(table_data)-1, i)].set_facecolor('#cce5ff')
        table[(len(table_data)-1, i)].set_text_props(weight='bold')

    ax4.set_title('Detailed Statistics', fontsize=12, weight='bold', pad=20)

    # 5. 右下のサマリー情報
    ax5 = fig.add_subplot(gs[2, 2])
    ax5.axis('off')

    summary_text = f"""
📊 TEST SUMMARY

Total:         {total}
✅ Passed:     {results['total_passed']}
❌ Failed:     {results['total_failed']}
📈 Rate:       {results['total_passed']/total*100:.2f}%

Modules:       {len(results['modules'])}
Timestamp:
{results['timestamp'][:10]}
{results['timestamp'][11:19]}
    """

    ax5.text(0.5, 0.5, summary_text, ha='center', va='center',
            fontsize=10, family='monospace', weight='bold',
            bbox=dict(boxstyle='round', facecolor='lightyellow', alpha=0.7))

    # 全体タイトル
    fig.suptitle('🧪 Thomson Ring Simulator - Test Results Dashboard\nAgent ↔ User View',
                fontsize=16, weight='bold', y=0.98)

    # 保存
    output_dir = Path(__file__).parent.parent / 'data'
    output_dir.mkdir(parents=True, exist_ok=True)

    output_path = output_dir / 'test_dashboard.png'
    plt.savefig(output_path, dpi=150, bbox_inches='tight')
    print(f"\n✅ Dashboard saved to {output_path}")

    plt.show()


def save_results_json(results: dict[str, Any]) -> None:
    """結果をJSON形式で保存"""

    # Agent用フォーマット
    agent_data = {
        'timestamp': results['timestamp'],
        'summary': {
            'total': results['total_passed'] + results['total_failed'],
            'passed': results['total_passed'],
            'failed': results['total_failed'],
            'success_rate': f"{results['total_passed']/(results['total_passed']+results['total_failed'])*100:.2f}%"
        },
        'by_module': {}
    }

    for module in sorted(results['modules'].keys()):
        p = results['modules'][module]['passed']
        f = results['modules'][module]['failed']
        t = p + f
        agent_data['by_module'][module] = {
            'passed': p,
            'failed': f,
            'total': t,
            'rate': f"{p/t*100:.2f}%" if t > 0 else "N/A"
        }

    output_dir = Path(__file__).parent.parent / 'data'
    output_dir.mkdir(parents=True, exist_ok=True)

    with open(output_dir / 'test_results_agent.json', 'w', encoding='utf-8') as f:
        json.dump(agent_data, f, indent=2, ensure_ascii=False)

    print(f"✅ Agent data saved to {output_dir / 'test_results_agent.json'}")


def print_summary(results: dict[str, Any]) -> None:
    """テキスト形式でサマリーを表示"""

    print("\n" + "="*70)
    print("TEST EXECUTION SUMMARY".center(70))
    print("="*70)

    total = results['total_passed'] + results['total_failed']
    print(f"\n📊 Total Tests: {total}")
    print(f"✅ Passed: {results['total_passed']}")
    print(f"❌ Failed: {results['total_failed']}")
    print(f"📈 Success Rate: {results['total_passed']/total*100:.2f}%")

    print(f"\n📋 By Module:")
    for module in sorted(results['modules'].keys()):
        p = results['modules'][module]['passed']
        f = results['modules'][module]['failed']
        t = p + f
        rate = f"{p/t*100:.1f}%" if t > 0 else "N/A"
        status = "✅" if f == 0 else "⚠️ "
        print(f"  {status} {module:<45} {p:3}/{t:<3} ({rate})")

    print("\n" + "="*70 + "\n")


def main() -> None:
    """メイン処理"""

    print("🚀 Starting Test Dashboard Generation...\n")

    # テストを実行
    results = run_and_parse_tests()

    # サマリーを表示
    print_summary(results)

    # グラフを作成
    print("📈 Creating dashboard visualization...")
    create_dashboard(results)

    # JSON形式で保存
    print("💾 Saving results...")
    save_results_json(results)

    print("✨ All done!")


if __name__ == '__main__':
    main()
