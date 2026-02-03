#!/usr/bin/env python3
"""
トムソンリングシミュレーター - リアルタイム可視化

シミュレーションの挙動をリアルタイムでアニメーション表示します。
電流、速度、位置、温度などを同時に可視化。
"""

import sys
import json
import argparse
from pathlib import Path

import numpy as np
import matplotlib.pyplot as plt
from matplotlib.animation import FuncAnimation
import matplotlib.patches as patches

# kakouモジュールをインポート
try:
    import kakou
except ImportError:
    print("❌ Error: kakou module not found!")
    print("Please build the Rust library first:")
    print("  cargo build --release")
    print("  maturin develop --release")
    sys.exit(1)


class SimulationVisualizer:
    """シミュレーション結果を可視化するクラス"""

    def __init__(self, log_data: list[dict], config: dict):
        self.log_data = log_data
        self.config = config

        # データを抽出
        self.time = np.array([entry.get('time', 0.0) for entry in log_data])
        self.z = np.array([entry.get('z', 0.0) for entry in log_data])
        self.v_z = np.array([entry.get('v_z', 0.0) for entry in log_data])
        self.i_coil = np.array([entry.get('current_coil', 0.0) for entry in log_data])
        self.i_ring = np.array([entry.get('current_ring', 0.0) for entry in log_data])
        self.v_cap = np.array([entry.get('voltage_cap', 0.0) for entry in log_data])
        self.temp_coil = np.array([entry.get('temp_coil', 293.15) for entry in log_data])
        self.temp_ring = np.array([entry.get('temp_ring', 293.15) for entry in log_data])
        self.force_z = np.array([entry.get('generated_force_z', 0.0) for entry in log_data])

    def create_static_plot(self, save_path: str = None):
        """静的なグラフを作成"""

        fig = plt.figure(figsize=(16, 12))

        # 1. 位置（高さ）の推移
        ax1 = plt.subplot(3, 3, 1)
        ax1.plot(self.time * 1000, self.z * 100, 'b-', linewidth=2)
        ax1.set_xlabel('Time (ms)')
        ax1.set_ylabel('Height (cm)')
        ax1.set_title('Ring Height vs Time')
        ax1.grid(True, alpha=0.3)
        ax1.axhline(y=0, color='r', linestyle='--', alpha=0.5, label='Ground')
        ax1.legend()

        # 2. 速度の推移
        ax2 = plt.subplot(3, 3, 2)
        ax2.plot(self.time * 1000, self.v_z, 'g-', linewidth=2)
        ax2.set_xlabel('Time (ms)')
        ax2.set_ylabel('Velocity (m/s)')
        ax2.set_title('Ring Velocity vs Time')
        ax2.grid(True, alpha=0.3)
        ax2.axhline(y=0, color='r', linestyle='--', alpha=0.5)

        # 3. コイル電流
        ax3 = plt.subplot(3, 3, 3)
        ax3.plot(self.time * 1000, self.i_coil, 'r-', linewidth=2, label='Coil')
        ax3.set_xlabel('Time (ms)')
        ax3.set_ylabel('Current (A)')
        ax3.set_title('Coil Current vs Time')
        ax3.grid(True, alpha=0.3)
        ax3.legend()

        # 4. リング電流
        ax4 = plt.subplot(3, 3, 4)
        ax4.plot(self.time * 1000, self.i_ring, 'orange', linewidth=2, label='Ring')
        ax4.set_xlabel('Time (ms)')
        ax4.set_ylabel('Current (A)')
        ax4.set_title('Ring Current vs Time')
        ax4.grid(True, alpha=0.3)
        ax4.legend()

        # 5. コンデンサ電圧
        ax5 = plt.subplot(3, 3, 5)
        ax5.plot(self.time * 1000, self.v_cap, 'purple', linewidth=2)
        ax5.set_xlabel('Time (ms)')
        ax5.set_ylabel('Voltage (V)')
        ax5.set_title('Capacitor Voltage vs Time')
        ax5.grid(True, alpha=0.3)

        # 6. ローレンツ力
        ax6 = plt.subplot(3, 3, 6)
        ax6.plot(self.time * 1000, self.force_z, 'brown', linewidth=2)
        ax6.set_xlabel('Time (ms)')
        ax6.set_ylabel('Force (N)')
        ax6.set_title('Lorentz Force vs Time')
        ax6.grid(True, alpha=0.3)
        ax6.axhline(y=0, color='r', linestyle='--', alpha=0.5)

        # 7. 温度（コイル＆リング）
        ax7 = plt.subplot(3, 3, 7)
        ax7.plot(self.time * 1000, self.temp_coil - 273.15, 'r-', linewidth=2, label='Coil')
        ax7.plot(self.time * 1000, self.temp_ring - 273.15, 'b-', linewidth=2, label='Ring')
        ax7.set_xlabel('Time (ms)')
        ax7.set_ylabel('Temperature (°C)')
        ax7.set_title('Temperature vs Time')
        ax7.grid(True, alpha=0.3)
        ax7.legend()

        # 8. エネルギー
        ax8 = plt.subplot(3, 3, 8)
        # 運動エネルギー（簡易計算）
        mass = 0.01  # kg （仮）
        ke = 0.5 * mass * self.v_z**2
        # コンデンサエネルギー
        cap = 0.1  # F （仮）
        ce = 0.5 * cap * self.v_cap**2

        ax8.plot(self.time * 1000, ke, 'g-', linewidth=2, label='Kinetic')
        ax8.plot(self.time * 1000, ce, 'purple', linewidth=2, label='Capacitor')
        ax8.plot(self.time * 1000, ke + ce, 'k--', linewidth=2, label='Total')
        ax8.set_xlabel('Time (ms)')
        ax8.set_ylabel('Energy (J)')
        ax8.set_title('Energy vs Time')
        ax8.grid(True, alpha=0.3)
        ax8.legend()
        ax8.set_yscale('log')

        # 9. 位相図（位置 vs 速度）
        ax9 = plt.subplot(3, 3, 9)
        scatter = ax9.scatter(self.z * 100, self.v_z, c=self.time * 1000,
                            cmap='viridis', s=10, alpha=0.6)
        ax9.set_xlabel('Height (cm)')
        ax9.set_ylabel('Velocity (m/s)')
        ax9.set_title('Phase Diagram (Position vs Velocity)')
        ax9.grid(True, alpha=0.3)
        cbar = plt.colorbar(scatter, ax=ax9)
        cbar.set_label('Time (ms)')

        plt.suptitle('Thomson Ring Simulator - Complete Analysis',
                    fontsize=16, weight='bold')
        plt.tight_layout()

        if save_path:
            plt.savefig(save_path, dpi=150, bbox_inches='tight')
            print(f"✅ Plot saved to {save_path}")

        plt.show()

    def create_animation(self, save_path: str = None, interval: int = 50):
        """アニメーションを作成"""

        fig = plt.figure(figsize=(18, 10))

        # サブプロット配置
        gs = fig.add_gridspec(3, 4, hspace=0.3, wspace=0.3)

        # 1. リングの物理的位置（アニメーション）
        ax_ring = fig.add_subplot(gs[:2, 0])
        ax_ring.set_xlim(-0.05, 0.05)
        ax_ring.set_ylim(-0.05, max(self.z) + 0.05)
        ax_ring.set_xlabel('X (m)')
        ax_ring.set_ylabel('Z (m)')
        ax_ring.set_title('Ring Position (Physical)')
        ax_ring.grid(True, alpha=0.3)
        ax_ring.axhline(y=0, color='brown', linewidth=3, label='Ground')

        # コイル描画
        coil_radius = 0.03
        coil = patches.Circle((0, 0), coil_radius, fill=False,
                             edgecolor='red', linewidth=3, label='Coil')
        ax_ring.add_patch(coil)

        # リング（動的）
        ring_inner = 0.008
        ring_outer = 0.0095
        ring_height = 0.01
        ring_patch = patches.Rectangle((-ring_outer, 0), ring_outer * 2, ring_height,
                                       fill=True, facecolor='blue', alpha=0.7)
        ax_ring.add_patch(ring_patch)
        ax_ring.legend(loc='upper right')

        # 2. 高さの推移
        ax_height = fig.add_subplot(gs[0, 1:])
        line_height, = ax_height.plot([], [], 'b-', linewidth=2)
        ax_height.set_xlim(0, self.time[-1] * 1000)
        ax_height.set_ylim(min(self.z) * 100 - 1, max(self.z) * 100 + 1)
        ax_height.set_xlabel('Time (ms)')
        ax_height.set_ylabel('Height (cm)')
        ax_height.set_title('Ring Height')
        ax_height.grid(True, alpha=0.3)
        vline_height = ax_height.axvline(x=0, color='r', linestyle='--', alpha=0.5)

        # 3. 速度の推移
        ax_velocity = fig.add_subplot(gs[1, 1:])
        line_velocity, = ax_velocity.plot([], [], 'g-', linewidth=2)
        ax_velocity.set_xlim(0, self.time[-1] * 1000)
        ax_velocity.set_ylim(min(self.v_z) - 1, max(self.v_z) + 1)
        ax_velocity.set_xlabel('Time (ms)')
        ax_velocity.set_ylabel('Velocity (m/s)')
        ax_velocity.set_title('Ring Velocity')
        ax_velocity.grid(True, alpha=0.3)
        vline_velocity = ax_velocity.axvline(x=0, color='r', linestyle='--', alpha=0.5)

        # 4. 電流（コイル＆リング）
        ax_current = fig.add_subplot(gs[2, 1:])
        line_coil, = ax_current.plot([], [], 'r-', linewidth=2, label='Coil')
        line_ring, = ax_current.plot([], [], 'orange', linewidth=2, label='Ring')
        ax_current.set_xlim(0, self.time[-1] * 1000)
        y_max = max(max(abs(self.i_coil)), max(abs(self.i_ring))) * 1.1
        ax_current.set_ylim(-y_max, y_max)
        ax_current.set_xlabel('Time (ms)')
        ax_current.set_ylabel('Current (A)')
        ax_current.set_title('Currents')
        ax_current.grid(True, alpha=0.3)
        ax_current.legend()
        vline_current = ax_current.axvline(x=0, color='r', linestyle='--', alpha=0.5)

        # 5. 情報表示
        ax_info = fig.add_subplot(gs[2, 0])
        ax_info.axis('off')
        info_text = ax_info.text(0.1, 0.5, '', transform=ax_info.transAxes,
                                fontsize=10, verticalalignment='center',
                                family='monospace',
                                bbox=dict(boxstyle='round', facecolor='wheat', alpha=0.5))

        # アニメーション関数
        def init():
            line_height.set_data([], [])
            line_velocity.set_data([], [])
            line_coil.set_data([], [])
            line_ring.set_data([], [])
            return line_height, line_velocity, line_coil, line_ring, ring_patch, info_text

        def animate(frame):
            # データ更新
            t_data = self.time[:frame] * 1000

            line_height.set_data(t_data, self.z[:frame] * 100)
            line_velocity.set_data(t_data, self.v_z[:frame])
            line_coil.set_data(t_data, self.i_coil[:frame])
            line_ring.set_data(t_data, self.i_ring[:frame])

            # リング位置更新
            ring_patch.set_y(self.z[frame])

            # 垂直線更新
            current_time = self.time[frame] * 1000
            vline_height.set_xdata([current_time, current_time])
            vline_velocity.set_xdata([current_time, current_time])
            vline_current.set_xdata([current_time, current_time])

            # 情報更新
            info_str = f"""
Time:     {self.time[frame]*1000:.2f} ms
Height:   {self.z[frame]*100:.2f} cm
Velocity: {self.v_z[frame]:.2f} m/s
I_coil:   {self.i_coil[frame]:.1f} A
I_ring:   {self.i_ring[frame]:.1f} A
V_cap:    {self.v_cap[frame]:.1f} V
T_coil:   {self.temp_coil[frame]-273.15:.1f} °C
T_ring:   {self.temp_ring[frame]-273.15:.1f} °C
Force:    {self.force_z[frame]:.2f} N
            """
            info_text.set_text(info_str)

            return line_height, line_velocity, line_coil, line_ring, ring_patch, info_text

        anim = FuncAnimation(fig, animate, init_func=init,
                           frames=len(self.time), interval=interval,
                           blit=True, repeat=True)

        plt.suptitle('Thomson Ring Simulator - Real-time Animation',
                    fontsize=16, weight='bold')

        if save_path:
            print(f"💾 Saving animation to {save_path}...")
            anim.save(save_path, writer='pillow', fps=20, dpi=100)
            print(f"✅ Animation saved to {save_path}")

        plt.show()


def run_simulation_and_visualize(
    charging_voltage: float = 30.0,  # 正規設定：30V
    capacitance: float = 0.1,        # 正規設定：0.1F
    animation: bool = False,
    save_plot: str = None,
    save_anim: str = None
):
    """シミュレーションを実行して可視化"""

    print("🚀 Starting Thomson Ring Simulation...")

    # 設定
    config = kakou.SimConfig()
    config.charging_voltage = charging_voltage
    config.capacitance = capacitance
    config.dt = 1.0e-6
    config.simulation_duration = 0.1  # 100 ms（リアルなタイムスケール）

    params = kakou.SimParams()

    print(f"⚙️  Configuration:")
    print(f"   Charging Voltage: {charging_voltage} V")
    print(f"   Capacitance: {capacitance} F")
    print(f"   Time Step: {config.dt} s")
    print(f"   Duration: {config.simulation_duration} s")

    # シミュレーション実行
    print("\n⏳ Running simulation...")
    final_distance, max_velocity, log_json, exit_reason = kakou.run_simulation(
        config, params, True
    )

    print(f"\n✅ Simulation complete!")
    print(f"   Exit Reason: {exit_reason}")
    print(f"   Final Distance: {final_distance:.4f} m")
    print(f"   Max Velocity: {max_velocity:.4f} m/s")

    # ログデータをパース
    log_data = json.loads(log_json)
    print(f"   Log Entries: {len(log_data)}")

    if not log_data:
        print("❌ No log data available!")
        print("   This may indicate numerical divergence early in simulation.")
        return

    if len(log_data) < 2:
        print(f"⚠️  Warning: Only {len(log_data)} log entries. Simulation may have diverged quickly.")
        print("   Try with lower voltage or reduced time step.")

    # 可視化
    print("\n📊 Creating visualization...")
    # PyO3のクラスは__dict__を持たないので、必要な情報を辞書で渡す
    config_dict = {
        'charging_voltage': charging_voltage,
        'capacitance': capacitance,
    }
    vis = SimulationVisualizer(log_data, config_dict)

    if animation:
        print("🎬 Creating animation...")
        vis.create_animation(save_path=save_anim, interval=50)
    else:
        print("📈 Creating static plot...")
        vis.create_static_plot(save_path=save_plot)


def main():
    """メイン処理"""

    parser = argparse.ArgumentParser(
        description='Thomson Ring Simulator - Real-time Visualizer',
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
Examples:
  %(prog)s                              # Basic visualization
  %(prog)s --animation                  # Show animation
  %(prog)s --voltage 50                 # Higher voltage
  %(prog)s --save simulation.png        # Save plot
  %(prog)s --animation --save-anim sim.gif  # Save animation
        """
    )

    parser.add_argument('--voltage', type=float, default=30.0,
                       help='Charging voltage (V)')
    parser.add_argument('--capacitance', type=float, default=0.1,
                       help='Capacitance (F)')
    parser.add_argument('--animation', action='store_true',
                       help='Show animation instead of static plot')
    parser.add_argument('--save', type=str, default=None,
                       help='Save static plot to file')
    parser.add_argument('--save-anim', type=str, default=None,
                       help='Save animation to file (GIF)')

    args = parser.parse_args()

    # デフォルトの保存先
    if args.save is None and not args.animation:
        args.save = 'data/simulation_plot.png'

    try:
        run_simulation_and_visualize(
            charging_voltage=args.voltage,
            capacitance=args.capacitance,
            animation=args.animation,
            save_plot=args.save,
            save_anim=args.save_anim
        )
    except Exception as e:
        print(f"\n❌ Error: {e}")
        import traceback
        traceback.print_exc()
        sys.exit(1)


if __name__ == '__main__':
    main()
