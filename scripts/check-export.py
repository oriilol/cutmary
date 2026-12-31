#!/usr/bin/env python3
"""Check a local 1440p H.264 export without creating intermediate files."""

import argparse
import json
from pathlib import Path
import subprocess
import sys


def check(path):
    probe = subprocess.check_output([
        "ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
        "stream=codec_name,width,height,r_frame_rate,nb_frames", "-of", "json", str(path),
    ])
    streams = json.loads(probe)["streams"]
    if not streams:
        sys.exit("No video stream found")
    video = streams[0]
    size = video["width"], video["height"]
    print(f"{video['codec_name']} {size[0]}x{size[1]} {video['r_frame_rate']} fps", flush=True)

    # Inspect the final file, including the software encoder fallback. Zeroed
    # chroma is very different from black, for which both planes average 128.
    cmd = [
        "ffmpeg", "-nostdin", "-v", "error", "-xerror", "-threads", "2",
        "-i", str(path), "-map", "0:v:0", "-map", "0:a?", "-vf",
        "scale=160:90,format=yuv420p,signalstats,metadata=print:file=-",
        "-fps_mode", "passthrough", "-threads", "1", "-f", "null", "-",
    ]
    frames = suspect = 0
    values = {}
    with subprocess.Popen(cmd, stdout=subprocess.PIPE, text=True) as proc:
        for line in proc.stdout:
            key, _, value = line.partition("=")
            channel = key.removeprefix("lavfi.signalstats.")
            if channel in ("YAVG", "UAVG", "VAVG"):
                values[channel] = float(value)
                if len(values) == 3:
                    frames += 1
                    if values["YAVG"] < 8 and values["UAVG"] < 16 and values["VAVG"] < 16:
                        suspect += 1
                    values.clear()
        if proc.wait():
            sys.exit("Decoding failed")
    print(f"Decoded {frames} frames, {suspect} with near-zero Y, U and V")
    expected = video.get("nb_frames")
    if not frames or (expected and int(expected) != frames):
        sys.exit("Unexpected frame count")
    if video["codec_name"] != "h264" or sorted(size) != [1440, 2560] or suspect:
        sys.exit("Export failed the 1440p H.264 checks")
    print("File checks passed. Verify the encoder in the runtime log and review the picture.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("file", type=Path)
    try:
        check(parser.parse_args().file.resolve(strict=True))
    except (OSError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
