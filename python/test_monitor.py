し#!/usr/bin/env python3
"""
リアルタイムテスト監視ダッシュボード

テストの進捗状況をリアルタイムで監視し、結果を可視化します。
"""

import json
import subprocess
import sys
import time
import re
from pathlib import Path
from typing import Any
from datetime import datetime
from collections import defaultdict

import numpy as np
import matplotlib.pyplot as plt
from matplotlib.animation import FuncAnimation
import matplotlib.patches as mpatches


def run_tests_with_progress() -> tuple[str, list[dict[str, Any]]]:
    """テストをリアルタイム出力で実行して進捗を取得"""

    print("🧪 Running Rust tests with real-time monitoring...\n")

    progress = []
    start_time = time.time()

    process = subprocess.Popen(
        ["cargo", "test", "--lib", "--", "--nocapture"],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        cwd=Path(__file__).parent.parent
    )

    output_lines = []
    test_count = 0

    for line in process.stdout:
        output_lines.append(line)
        print(line, end='', flush=True)

        # テスト結果をリアルタイムでパース
        if ' ... ' in line and ('ok' in line or 'FAILED' in line):
            test_count += 1
            elapsed = time.time() - start_time

            match = re.search(r'test (.+?) \.\.\. (ok|FAILED)', line)
            if match:
                status = 'PASSED' if match.group(2) == 'ok' else 'FAILED'
                progress.append({
                    'test_num': test_count,
                    'time': elapsed,
                    'status': status,
                    'name': match.group(1),
                })

                # 進捗表示
                bar_length = 40
                filled = int(bar_length * test_count / 50)  # 50テストと仮定
                bar = '█' * filled + '░' * (bar_length - filled)
                print(f"  [{bar}] {test_count}/50 tests", end='\r')

    process.wait()
    full_output = ''.join(output_lines)

    return full_output, progress


def create_progress_visualization(progress: list[dict[str, Any]]) -> None:
    """進捗データを可視化"""

    if not progress:
        print("No progress data available")
        return

    fig, axes = plt.subplots(2, 2, figsize=(14, 10))

    # 1. テスト数の推移
    ax1 = axes[0, 0]
    test_nums = [p['test_num'] for p in progress]
    times = [p['time'] for p in progress]

    ax1.plot(times, test_nums, 'b-o', linewidth=2, markersize=4)
    ax1.set_xlabel('Time (s)')
    ax1.set_ylabel('Test Number')
    ax1.set_title('Test Execution Progress Over Time')
    ax1.grid(True, alpha=0.3)

    # 2. 実行時間の累積分布
    ax2 = axes[0, 1]
    passed_times = [p['time'] for p in progress if p['status'] == 'PASSED']
    failed_times = [p['time'] for p in progress if p['status'] == 'FAILED']

    if passed_times:
        ax2.scatter(passed_times, [1]*len(passed_times), c='green', s=100,
                   alpha=0.6, label=f'Passed ({len(passed_times)})', marker='o')
    if failed_times:
        ax2.scatter(failed_times, [1]*len(failed_times), c='red', s=100,
                   alpha=0.6, label=f'Failed ({len(failed_times)})', marker='x')

    ax2.set_xlabel('Execution Time (s)')
    ax2.set_ylabel('Status')
    ax2.set_title('Test Status Timeline')
    ax2.set_yticks([])
    ax2.legend()
    ax2.grid(True, alpha=0.3, axis='x')

    # 3. 成功率の推移
    ax3 = axes[1, 0]
    passed_count = 0
    passed_rates = []
    test_indices = []

    for p in progress:
        if p['status'] == 'PASSED':
            passed_count += 1
        rate = passed_count / p['test_num'] * 100
        passed_rates.append(rate)
        test_indices.append(p['test_num'])

    ax3.plot(test_indices, passed_rates, 'g-', linewidth=2, label='Success Rate')
    ax3.axhline(y=100, color='r', linestyle='--', alpha=0.3, label='Target (100%)')
    ax3.set_xlabel('Test Number')
    ax3.set_ylabel('Success Rate (%)')
    ax3.set_title('Cumulative Success Rate')
    ax3.set_ylim(0, 105)
    ax3.grid(True, alpha=0.3)
    ax3.legend()

    # 4. テスト実行の統計情報
    ax4 = axes[1, 1]
    ax4.axis('off')

    total_tests = len(progress)
    passed = sum(1 for p in progress if p['status'] == 'PASSED')
    failed = total_tests - passed
    total_time = progress[-1]['time'] if progress else 0
    avg_time = total_time / total_tests if total_tests > 0 else 0

    stats_text = f"""
📊 TEST EXECUTION STATISTICS

Total Tests:           {total_tests}
Passed:                {passed} ✅
Failed:                {failed} ❌
Success Rate:          {passed/total_tests*100:.2f}%

Execution Time:        {total_time:.3f} s
Average per Test:      {avg_time:.3f} s
Throughput:            {total_tests/total_time:.1f} tests/sec

First Test:            {progress[0]['name'][:50]}...
Last Test:             {progress[-1]['name'][:50]}...
    """

    ax4.text(0.1, 0.5, stats_text, fontsize=10, verticalalignment='center',
            family='monospace', bbox=dict(boxstyle='round', facecolor='lightblue', alpha=0.5))

    plt.suptitle('🚀 Real-time Test Execution Monitoring', fontsize=16, weight='bold')
    plt.tight_layout()

    output_path = Path(__file__).parent.parent / 'data' / 'test_progress.png'
    output_path.parent.mkdir(parents=True, exist_ok=True)
    plt.savefig(output_path, dpi=150, bbox_inches='tight')
    print(f"\n✅ Progress visualization saved to {output_path}")

    plt.show()


def parse_final_results(output: str) -> dict[str, Any]:
    """最終結果をパース"""

    results = {
        'total': 0,
        'passed': 0,
        'failed': 0,
        'modules': defaultdict(lambda: {'passed': 0, 'failed': 0}),
    }

    # 最終結果行をパース
    match = re.search(r'test result:.*?(\d+) passed.*?(\d+) failed', output)
    if match:
        results['passed'] = int(match.group(1))
        results['failed'] = int(match.group(2))
        results['total'] = results['passed'] + results['failed']

    # モジュール別結果
    for line in output.split('\n'):
        if ' ... ok' in line or ' ... FAILED' in line:
            match = re.search(r'test (.+?) \.\.\. (ok|FAILED)', line)
            if match:
                test_name = match.group(1)
                status = match.group(2)
                module = '::'.join(test_name.split('::')[:-1]) if '::' in test_name else 'unknown'

                if status == 'ok':
                    results['modules'][module]['passed'] += 1
                else:
                    results['modules'][module]['failed'] += 1

    return results


def create_final_report(output: str, progress: list[dict[str, Any]]) -> None:
    """最終レポートを作成"""

    results = parse_final_results(output)

    report = {
        'timestamp': datetime.now().isoformat(),
        'summary': results,
        'progress': progress,
        'metrics': {}
    }

    if progress:
        total_time = progress[-1]['time']
        report['metrics'] = {
            'total_execution_time': f"{total_time:.3f}s",
            'average_time_per_test': f"{total_time/len(progress):.3f}s" if progress else "N/A",
            'throughput': f"{len(progress)/total_time:.1f} tests/sec" if total_time > 0 else "N/A",
        }

    # JSON形式で保存
    output_path = Path(__file__).parent.parent / 'data' / 'test_execution_report.json'
    output_path.parent.mkdir(parents=True, exist_ok=True)

    with open(output_path, 'w', encoding='utf-8') as f:
        json.dump(report, f, indent=2, ensure_ascii=False)

    print(f"✅ Final report saved to {output_path}")

    # テキスト形式でも保存
    report_text = f"""
TEST EXECUTION FINAL REPORT
{'='*60}

Timestamp: {report['timestamp']}

SUMMARY
{'-'*60}
Total Tests:     {results['total']}
Passed:          {results['passed']} ✅
Failed:          {results['failed']} ❌
Success Rate:    {results['passed']/results['total']*100:.2f}%

METRICS
{'-'*60}
Total Time:      {report['metrics'].get('total_execution_time', 'N/A')}
Avg per Test:    {report['metrics'].get('average_time_per_test', 'N/A')}
Throughput:      {report['metrics'].get('throughput', 'N/A')}

BY MODULE
{'-'*60}
"""

    for module in sorted(results['modules'].keys()):
        data = results['modules'][module]
        total_m = data['passed'] + data['failed']
        rate = f"{data['passed']/total_m*100:.1f}%" if total_m > 0 else "N/A"
        report_text += f"{module:<40} {data['passed']:>3}/{total_m:<3} ({rate})\n"

    report_path = Path(__file__).parent.parent / 'data' / 'test_final_report.txt'
    with open(report_path, 'w', encoding='utf-8') as f:
        f.write(report_text)

    print(f"✅ Report saved to {report_path}")
    print("\n" + report_text)


def main() -> None:
    """メイン処理"""
    print("🚀 Starting Real-time Test Monitoring Dashboard...\n")

    # テストを実行
    output, progress = run_tests_with_progress()

    print("\n" + "="*60)

    # 進捗を可視化
    print("📈 Creating progress visualization...")
    create_progress_visualization(progress)

    # 最終レポート作成
    print("📊 Generating final report...")
    create_final_report(output, progress)

    print("\n✨ Monitoring complete!")


if __name__ == '__main__':
    main()
