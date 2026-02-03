#!/usr/bin/env python3
"""
トムソンリングシミュレーター - テスト分析スイート

Rust側とPython側の両者から、テスト結果を可視化・分析するツール。
"""

import sys
import argparse
from pathlib import Path
from typing import Optional


def main() -> None:
    """メイン処理"""

    parser = argparse.ArgumentParser(
        description='🧪 Thomson Ring Simulator - Test Analysis Suite',
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  %(prog)s --analyze              # Run all analyses
  %(prog)s --quick                # Quick analysis only
  %(prog)s --detailed             # Detailed analysis
  %(prog)s --monitor              # Real-time monitoring
  %(prog)s --all                  # Run everything
        """
    )

    parser.add_argument('--analyze', action='store_true',
                       help='Run comprehensive test analysis')
    parser.add_argument('--quick', action='store_true',
                       help='Run quick test analysis')
    parser.add_argument('--detailed', action='store_true',
                       help='Run detailed test analysis')
    parser.add_argument('--monitor', action='store_true',
                       help='Run real-time test monitoring')
    parser.add_argument('--all', action='store_true',
                       help='Run all analyses')
    parser.add_argument('--no-graph', action='store_true',
                       help='Do not display graphs')

    args = parser.parse_args()

    # 何も指定されていない場合はヘルプを表示
    if not any([args.analyze, args.quick, args.detailed, args.monitor, args.all]):
        parser.print_help()
        sys.exit(1)

    python_dir = Path(__file__).parent

    # Quick analysis
    if args.quick or args.all:
        print("\n" + "="*70)
        print("🚀 STARTING QUICK TEST ANALYSIS")
        print("="*70 + "\n")

        sys.path.insert(0, str(python_dir))
        try:
            from test_analyzer import main as quick_main
            quick_main()
        except ImportError as e:
            print(f"❌ Failed to import test_analyzer: {e}")

    # Detailed analysis
    if args.detailed or args.all:
        print("\n" + "="*70)
        print("📊 STARTING DETAILED TEST ANALYSIS")
        print("="*70 + "\n")

        sys.path.insert(0, str(python_dir))
        try:
            from test_detailed_analyzer import main as detailed_main
            detailed_main()
        except ImportError as e:
            print(f"❌ Failed to import test_detailed_analyzer: {e}")

    # Comprehensive analysis
    if args.analyze or args.all:
        print("\n" + "="*70)
        print("🔬 STARTING COMPREHENSIVE TEST ANALYSIS")
        print("="*70 + "\n")

        # 両者の分析を統合
        from pathlib import Path
        import json

        data_dir = python_dir.parent / 'data'
        print(f"📁 Analysis data directory: {data_dir}")

        if (data_dir / 'test_results.json').exists():
            with open(data_dir / 'test_results.json', 'r', encoding='utf-8') as f:
                results = json.load(f)
                print(f"\n✅ Found test results from {results['timestamp']}")
                print(f"   Total: {results['passed'] + results['failed']} tests")
                print(f"   Passed: {results['passed']} | Failed: {results['failed']}")

    # Real-time monitoring
    if args.monitor or args.all:
        print("\n" + "="*70)
        print("⏱️  STARTING REAL-TIME TEST MONITORING")
        print("="*70 + "\n")

        sys.path.insert(0, str(python_dir))
        try:
            from test_monitor import main as monitor_main
            monitor_main()
        except ImportError as e:
            print(f"❌ Failed to import test_monitor: {e}")

    print("\n" + "="*70)
    print("✨ ALL ANALYSES COMPLETED")
    print("="*70 + "\n")

    # 結果サマリーを表示
    try:
        data_dir = Path(__file__).parent.parent / 'data'
        if (data_dir / 'test_results.json').exists():
            import json
            with open(data_dir / 'test_results.json', 'r', encoding='utf-8') as f:
                results = json.load(f)
                total = results['passed'] + results['failed']
                rate = results['passed'] / total * 100 if total > 0 else 0

                print(f"\n📊 FINAL SUMMARY")
                print(f"   Total Tests: {total}")
                print(f"   ✅ Passed: {results['passed']}")
                print(f"   ❌ Failed: {results['failed']}")
                print(f"   📈 Success Rate: {rate:.2f}%\n")
    except Exception as e:
        print(f"⚠️  Could not display summary: {e}")


if __name__ == '__main__':
    main()
