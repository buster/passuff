#!/usr/bin/env python3
"""Capture a real TUI screenshot from a headless Wayland terminal.

Starts a private headless sway compositor, displays the real passuff-tui
binary in a foot terminal at the requested cell grid, waits for the static
frame, and writes a grim screenshot whose PNG dimensions match the declared
pixel size.
"""

import argparse
import json
import os
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time


def parse_size(value: str) -> tuple[int, int]:
    width, height = value.split("x", 1)
    return int(width), int(height)


def png_dimensions(path: str) -> tuple[int, int]:
    with open(path, "rb") as handle:
        data = handle.read(24)
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        raise RuntimeError(f"{path}: not a valid PNG header")
    return struct.unpack(">II", data[16:24])


def terminate(process: subprocess.Popen | None) -> None:
    if process is None or process.poll() is not None:
        return
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        return
    try:
        process.wait(timeout=2)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        process.wait(timeout=2)


def find_window(tree: dict, app_id: str) -> dict | None:
    if tree.get("app_id") == app_id:
        return tree
    for child in tree.get("nodes", []) + tree.get("floating_nodes", []):
        found = find_window(child, app_id)
        if found is not None:
            return found
    return None


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True)
    parser.add_argument("--pixels", required=True)
    parser.add_argument("--cells", required=True)
    parser.add_argument("--binary", required=True)
    parser.add_argument("--config", required=True)
    parser.add_argument("--state", required=True)
    parser.add_argument("--wait-ms", type=int, default=1500)
    parser.add_argument("--arg", action="append", default=[])
    args = parser.parse_args()

    pixel_width, pixel_height = parse_size(args.pixels)
    cols, rows = parse_size(args.cells)
    runtime_dir = tempfile.mkdtemp(prefix="passuff-sway-")
    os.chmod(runtime_dir, 0o700)
    sway_config = os.path.join(runtime_dir, "sway.conf")
    with open(sway_config, "w", encoding="utf-8") as handle:
        handle.write(
            f"output HEADLESS-1 resolution {pixel_width}x{pixel_height}\n"
            "default_border none\n"
            "default_floating_border none\n"
            'for_window [app_id="passuff-shot"] floating enable, border none, move position 0 0\n'
        )

    env = os.environ.copy()
    env.pop("SWAYSOCK", None)
    env["XDG_RUNTIME_DIR"] = runtime_dir
    env["WLR_BACKENDS"] = "headless"
    env["WLR_LIBINPUT_NO_DEVICES"] = "1"
    env["WLR_RENDERER"] = "pixman"
    env["WLR_HEADLESS_OUTPUTS"] = "1"

    sway_log = open(os.path.join(runtime_dir, "sway.log"), "wb")
    sway = None
    foot = None
    try:
        sway = subprocess.Popen(
            ["sway", "-c", sway_config],
            env=env,
            stdout=sway_log,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        wayland_display = None
        sway_sock = None
        deadline = time.time() + 10
        while time.time() < deadline:
            entries = os.listdir(runtime_dir)
            waylands = [
                entry
                for entry in entries
                if entry.startswith("wayland-") and not entry.endswith(".lock")
            ]
            sway_socks = [entry for entry in entries if entry.startswith("sway-ipc.")]
            if waylands and sway_socks:
                wayland_display = waylands[0]
                sway_sock = os.path.join(runtime_dir, sway_socks[0])
                break
            if sway.poll() is not None:
                raise RuntimeError("sway exited before creating its Wayland socket")
            time.sleep(0.05)
        if wayland_display is None or sway_sock is None:
            raise RuntimeError("timed out waiting for headless sway")
        env["WAYLAND_DISPLAY"] = wayland_display
        env["SWAYSOCK"] = sway_sock

        command = [
            "foot",
            "--app-id=passuff-shot",
            f"--window-size-chars={cols}x{rows}",
            "--font=DejaVu Sans Mono:size=12",
            "--term=xterm-256color",
            args.binary,
            "--config",
            args.config,
            "--state",
            args.state,
            "--static-frame",
        ]
        command.extend(args.arg)
        foot_log = open(os.path.join(runtime_dir, "foot.log"), "wb")
        foot = subprocess.Popen(
            command,
            env=env,
            stdout=foot_log,
            stderr=subprocess.STDOUT,
            start_new_session=True,
        )

        node = None
        deadline = time.time() + 10
        while time.time() < deadline:
            if foot.poll() is not None:
                raise RuntimeError(
                    f"foot exited with status {foot.returncode}; "
                    f"log: {open(os.path.join(runtime_dir, 'foot.log')).read()[:1000]}"
                )
            tree = subprocess.run(
                ["swaymsg", "-t", "get_tree"],
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            if tree.returncode == 0:
                try:
                    node = find_window(json.loads(tree.stdout), "passuff-shot")
                except json.JSONDecodeError:
                    node = None
            if node is not None:
                break
            time.sleep(0.05)
        if node is None:
            raise RuntimeError("timed out waiting for the foot terminal window")
        rect = node.get("rect", {})
        if (rect.get("width"), rect.get("height")) != (pixel_width, pixel_height):
            raise RuntimeError(
                f"foot window is {rect.get('width')}x{rect.get('height')} px; "
                f"expected {pixel_width}x{pixel_height} px for {cols}x{rows} cells"
            )

        time.sleep(max(args.wait_ms, 0) / 1000.0)

        output_dir = os.path.dirname(os.path.abspath(args.output))
        os.makedirs(output_dir, exist_ok=True)
        grim = subprocess.run(
            ["grim", args.output],
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )
        if grim.returncode != 0:
            raise RuntimeError(f"grim failed: {grim.stderr.strip()}")
        actual = png_dimensions(args.output)
        if actual != (pixel_width, pixel_height):
            raise RuntimeError(
                f"screenshot is {actual[0]}x{actual[1]} px; "
                f"expected {pixel_width}x{pixel_height} px"
            )
        return 0
    finally:
        terminate(foot)
        terminate(sway)
        sway_log.close()
        shutil.rmtree(runtime_dir, ignore_errors=True)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as error:
        print(f"tui-screenshot: {error}", file=sys.stderr)
        sys.exit(1)
