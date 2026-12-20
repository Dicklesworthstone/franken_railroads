"""Sample each approved original offline. OCR is a search aid, never a confirmed identity."""
import argparse
from decimal import Decimal
from hashlib import file_digest, sha256
from hmac import compare_digest
from io import BytesIO
import json
from pathlib import Path
import subprocess

import capture
import collect
import expand


def vision():
    """Use installed macOS Vision through PyObjC. No provider or model download."""
    import objc
    import Foundation as ns
    objc.loadBundle("Vision", {}, bundle_path="/System/Library/Frameworks/Vision.framework")
    handler = objc.lookUpClass("VNImageRequestHandler")
    recognizer = objc.lookUpClass("VNRecognizeTextRequest")
    options = ns.NSDictionary.dictionary()

    def read(data):
        with objc.autorelease_pool():
            request = recognizer.alloc().init()
            request.setUsesLanguageCorrection_(False)
            request.setMinimumTextHeight_(0.006)
            image = ns.NSData.dataWithBytes_length_(data, len(data))
            job = handler.alloc().initWithData_options_(image, options)
            if not job.performRequests_error_([request], None):
                raise ValueError("Vision request failed")
            rows = []
            for result in request.results():
                reading = result.topCandidates_(1)[0]
                (x, y), (w, h) = result.boundingBox()
                rows.append(dict(text=str(reading.string()), score=round(reading.confidence(), 4),
                                 box=[round(n, 5) for n in (x, 1-y-h, w, h)]))
            return rows
    return read


def frames(stream):
    # The producer is ffmpeg's MJPEG encoder with metadata removed.
    pending = bytearray()
    while block := stream.read1(131072):
        pending.extend(block)
        end = pending.find(b"\xff\xd9")
        while end != -1:
            if not pending.startswith(b"\xff\xd8"):
                raise ValueError("invalid sample boundary")
            yield bytes(pending[:end+2])
            del pending[:end+2]
            end = pending.find(b"\xff\xd9")
        if len(pending) > 32*1024*1024:
            raise ValueError("sample too large")
    if pending:
        raise ValueError("truncated sample")


def source(root, key):
    if key in collect.FILMS:
        folder = root.parent / "railfan/films"
    elif key in expand.SOURCES["films"]:
        folder = root / "videos"
    else:
        raise ValueError(f"unregistered film {key}")
    folder = capture.external(folder)
    row, = [r for r in expand.records(folder) if r["file"] == key+".webm"]
    if not row["accepted"]:
        raise ValueError(f"unavailable film {key}")
    movie = folder / row["file"]
    with movie.open("rb") as f:
        if movie.stat().st_size != row["bytes"] or not compare_digest(
                row["sha256"], file_digest(f, "sha256").hexdigest()):
            raise ValueError(f"changed movie {key}")
    return movie, row


def scan(root, key, read):
    from PIL import Image
    movie, row = source(root, key)
    metadata = capture.decode(subprocess.check_output([
        "ffprobe", "-v", "error", "-protocol_whitelist", "file", "-select_streams", "v:0",
        "-show_entries", "stream=width,height,r_frame_rate,codec_name:format=duration",
        "-of", "json", str(movie)], timeout=90), movie)
    stream, = metadata["streams"]
    duration = int(Decimal(metadata["format"]["duration"])*1000)
    if not 0 < duration <= 900000 or stream["width"]*stream["height"] > 3840*2160:
        raise ValueError(f"unexpected video limits {key}")
    step = 1 if key in collect.FILMS else 2
    target = root/key
    target.mkdir()
    print("Reading", key, duration, "ms", flush=True)
    cmd = ["ffmpeg", "-nostdin", "-v", "error", "-xerror", "-threads", "5",
           "-protocol_whitelist", "file", "-i", str(movie), "-an", "-map_metadata", "-1",
           "-vf", rf"select=gte(t\,selected_n*{step})", "-fps_mode", "vfr",
           "-c:v", "mjpeg", "-threads", "2", "-q:v", "2", "-f", "image2pipe", "-"]
    count = 0
    with (target/"frames.jsonl").open("x") as out, subprocess.Popen(cmd, stdout=subprocess.PIPE) as proc:
        for i, data in enumerate(frames(proc.stdout)):
            at = i*step*1000
            if at >= duration:
                raise ValueError("extra frame")
            rows = read(data)
            with Image.open(BytesIO(data)) as img:
                img.draft("RGB", (420, 240))
                img.thumbnail((420, 300))
                with (target/f"{at}.jpg").open("xb") as f:
                    img.save(f, format="JPEG", quality=82)
            if rows:
                with (target/f"{at}-text.jpg").open("xb") as f:
                    f.write(data)
            print(json.dumps(dict(at_ms=at, sha256=sha256(data).hexdigest(), readings=rows)), file=out, flush=True)
            count += 1
        if proc.wait(timeout=30):
            raise ValueError(f"{key} decoder error")
    # WebM duration may include a fractional audio tail beyond the last picture.
    if not count or not 0 < duration-(count-1)*step*1000 <= step*1000+100:
        raise ValueError(f"incomplete frame count {count} for {key}")
    summary = dict(source=row["sha256"], video=stream, duration_ms=duration, step_ms=step*1000,
                   count=count, frames_sha256=sha256((target/"frames.jsonl").read_bytes()).hexdigest())
    with (target/"complete.json").open("x") as f:
        print(json.dumps(summary), file=f)
    print(key, count, "samples", flush=True)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("root", type=capture.external)
    p.add_argument("keys", nargs="+", choices=list(collect.FILMS)+list(expand.SOURCES["films"]))
    args = p.parse_args()
    reader = vision()
    for key in args.keys:
        scan(args.root, key, reader)
