#!/usr/bin/env python3
"""
Rust テスト詳細分析スクリプト

各テストの実行時間、失敗原因などを詳細に分析します。
"""

import json
import subprocess
import sys
import re
from pathlib import Path
from typing import Any
from datetime import datetime
from collections import defaultdict

import numpy as np
import matplotlib.pyplot as plt


def run_tests_verbose() -> str:
    """テストを詳細出力で実行"""
    print("🧪 Running Rust tests with verbose output...")
    result = subprocess.run(
        ["cargo", "test", "--lib", "--", "--nocapture", "--test-threads=1"],
        capture_output=True,
        text=True,
        cwd=Path(__file__).parent.parent
    )

    return result.stdout + result.stderr


def parse_detailed_results(output: str) -> dict[str, Any]:
    """詳細なテスト結果をパース"""
    results = {
        'tests': [],
        'modules': defaultdict(lambda: {'tests': [], 'total': 0, 'passed': 0}),
        'timing': {},
        'errors': [],
    }

    lines = output.split('\n')

    # テスト実行行をパース
    for line in lines:
        if ' ... ' in line and ('ok' in line or 'FAILED' in line):
            match = re.search(r'test (.+?) \.\.\. (ok|FAILED)', line)
            if match:
                test_name = match.group(1)
                status = 'PASSED' if match.group(2) == 'ok' else 'FAILED'

                module_name = '::'.join(test_name.split('::')[:-1])
                test_short_name = test_name.split('::')[-1]

                test_info = {
                    'full_name': test_name,
                    'module': module_name,
                    'name': test_short_name,
                    'status': status,
                }

                results['tests'].append(test_info)
                results['modules'][module_name]['tests'].append(test_info)
                results['modules'][module_name]['total'] += 1
                if status == 'PASSED':
                    results['modules'][module_name]['passed'] += 1

    # 実行時間をパース
    if 'running' in output:
        match = re.search(r'test result:.*\sin\s([0-9.]+)s', output)
        if match:
            results['timing']['total'] = float(match.group(1))

    return results


def create_comparison_chart(results: dict[str, Any]) -> None:
    """Agent側とUser側の分析結果を比較するチャート"""

    fig, axes = plt.subplots(2, 2, figsize=(14, 10))

    # 1. モジュール別テスト数
    ax1 = axes[0, 0]
    modules = list(results['modules'].keys())
    test_counts = [results['modules'][m]['total'] for m in modules]
    passed_counts = [results['modules'][m]['passed'] for m in modules]
    failed_counts = [results['modules'][m]['total'] - results['modules'][m]['passed']
                    for m in modules]

    x = np.arange(len(modules))
    width = 0.35

    ax1.bar(x - width/2, passed_counts, width, label='Passed', color='#2ecc71')
    ax1.bar(x + width/2, failed_counts, width, label='Failed', color='#e74c3c')

    ax1.set_xlabel('Module')
    ax1.set_ylabel('Test Count')
    ax1.set_title('Agent: Test Results by Module')
    ax1.set_xticks(x)
    module_labels = [m.replace('model::', '').replace('physics::', '').replace('simulator_tests::', '')
                     for m in modules]
    ax1.set_xticklabels(module_labels, rotation=45, ha='right')
    ax1.legend()
    ax1.grid(axis='y', alpha=0.3)

    # 2. 成功率ガンチャート
    ax2 = axes[0, 1]
    success_rates = []
    for m in modules:
        if results['modules'][m]['total'] > 0:
            rate = results['modules'][m]['passed'] / results['modules'][m]['total'] * 100
        else:
            rate = 0
        success_rates.append(rate)

    colors = ['#2ecc71' if rate == 100 else '#f39c12' if rate >= 80 else '#e74c3c'
              for rate in success_rates]
    bars = ax2.barh(module_labels, success_rates, color=colors)
    ax2.set_xlabel('Success Rate (%)')
    ax2.set_title('Agent: Success Rate by Module')
    ax2.set_xlim(0, 105)
    ax2.grid(axis='x', alpha=0.3)

    for bar, rate in zip(bars, success_rates):
        ax2.text(rate + 1, bar.get_y() + bar.get_height()/2,
                f'{rate:.1f}%', va='center', fontsize=9)

    # 3. テスト数分布（パイチャート）
    ax3 = axes[1, 0]
    total_tests = sum(test_counts)
    colors_pie = plt.cm.Set3(np.linspace(0, 1, len(modules)))
    wedges, texts, autotexts = ax3.pie(test_counts, labels=module_labels, autopct='%1.1f%%',
                                        colors=colors_pie, startangle=90)
    ax3.set_title(f'User: Test Distribution (Total: {total_tests})')
    for autotext in autotexts:
        autotext.set_color('white')
        autotext.set_weight('bold')

    # 4. テスト結果マトリックス
    ax4 = axes[1, 1]
    ax4.axis('off')

    summary_text = f"""
📊 COMPREHENSIVE TEST ANALYSIS

Total Tests:           {len(results['tests'])}
Modules:               {len(results['modules'])}

{'Module':<35} {'Passed':>8} {'Failed':>8} {'Rate':>8}
{'─'*60}
"""

    for m in sorted(modules):
        p = results['modules'][m]['passed']
        f = results['modules'][m]['total'] - p
        t = results['modules'][m]['total']
        rate = f"{p/t*100:.1f}%" if t > 0 else "N/A"
        short_m = m.replace('model::', '').replace('physics::', '').replace('simulator_tests::', '')
        summary_text += f"{short_m:<35} {p:>8} {f:>8} {rate:>8}\n"

    summary_text += f"{'─'*60}\n"
    p_total = sum(results['modules'][m]['passed'] for m in modules)
    f_total = sum(results['modules'][m]['total'] - results['modules'][m]['passed'] for m in modules)
    summary_text += f"{'TOTAL':<35} {p_total:>8} {f_total:>8} {p_total/(p_total+f_total)*100:>7.1f}%"

    ax4.text(0.05, 0.95, summary_text, transform=ax4.transAxes, fontsize=9,
            verticalalignment='top', family='monospace',
            bbox=dict(boxstyle='round', facecolor='wheat', alpha=0.3))

    plt.suptitle('🧪 Detailed Test Analysis: Agent ↔ User Comparison',
                fontsize=16, weight='bold')
    plt.tight_layout()

    output_path = Path(__file__).parent.parent / 'data' / 'test_detailed_analysis.png'
    output_path.parent.mkdir(parents=True, exist_ok=True)
    plt.savefig(output_path, dpi=150, bbox_inches='tight')
    print(f"✅ Detailed analysis saved to {output_path}")

    plt.show()


def export_agent_dashboard(results: dict[str, Any]) -> None:
    """Agent用ダッシュボード（JSON形式）をエクスポート"""

    dashboard = {
        'timestamp': datetime.now().isoformat(),
        'summary': {
            'total_tests': len(results['tests']),
            'modules': len(results['modules']),
            'passed': sum(results['modules'][m]['passed'] for m in results['modules']),
            'failed': sum(results['modules'][m]['total'] - results['modules'][m]['passed']
                         for m in results['modules']),
        },
        'by_module': {}
    }

    for module in sorted(results['modules'].keys()):
        data = results['modules'][module]
        passed = data['passed']
        total = data['total']
        failed = total - passed

        dashboard['by_module'][module] = {
            'total': total,
            'passed': passed,
            'failed': failed,
            'success_rate': f"{passed/total*100:.2f}%" if total > 0 else "N/A",
            'tests': [t['name'] for t in data['tests']],
        }

    output_path = Path(__file__).parent.parent / 'data' / 'test_dashboard.json'
    output_path.parent.mkdir(parents=True, exist_ok=True)

    with open(output_path, 'w', encoding='utf-8') as f:
        json.dump(dashboard, f, indent=2, ensure_ascii=False)

    print(f"✅ Agent dashboard exported to {output_path}")


def export_user_report(results: dict[str, Any]) -> None:
    """User用レポート（見やすいテキスト形式）をエクスポート"""

    report = "# テスト実行レポート\n\n"
    report += f"実行日時: {datetime.now().strftime('%Y-%m-%d %H:%M:%S')}\n\n"

    total_passed = sum(results['modules'][m]['passed'] for m in results['modules'])
    total_tests = sum(results['modules'][m]['total'] for m in results['modules'])
    total_failed = total_tests - total_passed

    report += "## 概要\n\n"
    report += f"- **総テスト数**: {total_tests}\n"
    report += f"- **成功**: {total_passed} ✅\n"
    report += f"- **失敗**: {total_failed} ❌\n"
    report += f"- **成功率**: {total_passed/total_tests*100:.2f}%\n\n"

    report += "## モジュール別結果\n\n"
    report += "| モジュール | 成功 | 失敗 | 合計 | 成功率 |\n"
    report += "|-----------|------|------|------|--------|\n"

    for module in sorted(results['modules'].keys()):
        data = results['modules'][module]
        passed = data['passed']
        total = data['total']
        failed = total - passed
        rate = f"{passed/total*100:.1f}%" if total > 0 else "N/A"
        short_name = module.replace('model::', 'M::').replace('physics::', 'P::').replace('simulator_tests::', 'S::')
        report += f"| {short_name:<25} | {passed:>4} | {failed:>4} | {total:>4} | {rate:>6} |\n"

    report += "\n## テスト詳細\n\n"
    for module in sorted(results['modules'].keys()):
        data = results['modules'][module]
        report += f"### {module}\n\n"
        report += f"成功: {data['passed']}/{data['total']}\n\n"
        report += "テスト一覧:\n"
        for test in data['tests']:
            status_emoji = "✅" if test['status'] == 'PASSED' else "❌"
            report += f"- {status_emoji} {test['name']}\n"
        report += "\n"

    output_path = Path(__file__).parent.parent / 'data' / 'test_report.md'
    output_path.parent.mkdir(parents=True, exist_ok=True)

    with open(output_path, 'w', encoding='utf-8') as f:
        f.write(report)

    print(f"✅ User report exported to {output_path}")


def main() -> None:
    """メイン処理"""
    print("🚀 Starting Detailed Test Analysis...\n")

    # テストを実行
    output = run_tests_verbose()

    # 詳細結果をパース
    results = parse_detailed_results(output)

    print(f"📊 Found {len(results['tests'])} tests in {len(results['modules'])} modules")

    # グラフ生成
    print("📈 Generating comparison chart...")
    create_comparison_chart(results)

    # Agent用ダッシュボードをエクスポート
    print("🤖 Exporting Agent dashboard...")
    export_agent_dashboard(results)

    # User用レポートをエクスポート
    print("👤 Exporting User report...")
    export_user_report(results)

    print("\n✨ Analysis complete!")


if __name__ == '__main__':
    main()
