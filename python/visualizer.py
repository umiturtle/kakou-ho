import argparse
import json
import sys
import time

import numpy as np
import matplotlib.pyplot as plt

import kakou


def parse_log(log_json: str) -> list[dict]:
    try:
        data = json.loads(log_json)
    except json.JSONDecodeError as exc:
        raise ValueError(f"Failed to parse log JSON: {exc}") from exc
    if not isinstance(data, list):
        raise ValueError("Log JSON must be a list of entries")
    return data


def build_series(entries: list[dict]) -> dict[str, np.ndarray]:
    if not entries:
        return {}
    
    all_keys = set()
    for entry in entries:
        all_keys.update(entry.keys())

    series: dict[str, np.ndarray] = {}
    for key in all_keys:
        series[key] = np.array([entry.get(key, 0.0) for entry in entries], dtype=float)
    return series


def plot_flight(series: dict[str, np.ndarray], *, save_path: str | None, show: bool) -> None:
    if not series:
        print("No log entries to visualize.")
        return

    time_data = series["time"]

    fig, axes = plt.subplots(3, 1, sharex=True, figsize=(10, 8))
    fig.suptitle("Ring Flight Visualization")

    axes[0].plot(time_data, series["z"], label="z (m)")
    axes[0].set_ylabel("Height (m)")
    axes[0].grid(True)
    axes[0].legend(loc="best")

    axes[1].plot(time_data, series["v_z"], label="v_z (m/s)")
    axes[1].set_ylabel("Velocity (m/s)")
    axes[1].grid(True)
    axes[1].legend(loc="best")

    axes[2].plot(time_data, series["current_coil"], label="coil current (A)")
    axes[2].plot(time_data, series["current_ring"], label="ring current (A)")
    axes[2].set_ylabel("Current (A)")
    axes[2].set_xlabel("Time (s)")
    axes[2].grid(True)
    axes[2].legend(loc="best")

    fig.tight_layout(rect=[0, 0.03, 1, 0.95])

    if save_path:
        fig.savefig(save_path, dpi=150)
        print(f"Saved plot to {save_path}")

    if show:
        plt.show()
    else:
        plt.close(fig)


def build_params_from_args(args: argparse.Namespace) -> kakou.SimParams:
    params = kakou.SimParams()
    params.mass_offset = args.mass_offset
    params.voltage_offset = args.voltage_offset
    params.r_circuit_offset = args.r_circuit_offset
    params.initial_z_error_z = args.initial_z_error_z
    params.drag_coeff_factor = args.drag_coeff_factor
    params.friction_factor = args.friction_factor
    params.wind_velocity_x = args.wind_velocity_x
    return params


def run(args: argparse.Namespace) -> int:
    config = kakou.SimConfig()
    params = build_params_from_args(args)
    
    start_time = time.time()
    final_distance, max_velocity, log_json = kakou.run_simulation(config, params, True)
    elapsed_time = time.time() - start_time

    entries = parse_log(log_json)
    series = build_series(entries)

    print(f"Simulation time: {elapsed_time:.6f} s")
    print(f"Final distance (m): {final_distance:.6f}")
    print(f"Max velocity (m/s): {max_velocity:.6f}")
    print(f"Log entries: {len(entries)}")
    print(f"Available variables: {', '.join(sorted(series.keys()))}")

    if args.log_out:
        with open(args.log_out, "w", encoding="utf-8") as file:
            json.dump(entries, file, indent=2)
        print(f"Saved log to {args.log_out}")

    plot_flight(series, save_path=args.save, show=not args.no_show)
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Visualize ring flight from Rust simulator")
    parser.add_argument("--mass-offset", type=float, default=0.0)
    parser.add_argument("--voltage-offset", type=float, default=0.0)
    parser.add_argument("--r-circuit-offset", type=float, default=0.0)
    parser.add_argument("--initial-z-error-z", type=float, default=0.0)
    parser.add_argument("--drag-coeff-factor", type=float, default=1.0)
    parser.add_argument("--friction-factor", type=float, default=1.0)
    parser.add_argument("--wind-velocity-x", type=float, default=0.0)
    parser.add_argument("--save", type=str, default=None, help="Save plot image to file")
    parser.add_argument("--log-out", type=str, default=None, help="Save log JSON to file")
    parser.add_argument("--no-show", action="store_true", help="Do not display the plot")
    return parser


def main() -> None:
    print("start")
    parser = build_parser()
    args = parser.parse_args()
    try:
        raise SystemExit(run(args))
    except Exception as exc:
        print(f"Error: {exc}", file=sys.stderr)
        raise SystemExit(1)


if __name__ == "__main__":
    main()
