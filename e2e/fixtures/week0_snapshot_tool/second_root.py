"""Print a fresh second-copy directory on a filesystem independent of <work>
(week0_snapshot_tool.sh setup). Usage: second_root.py <work> [<W0_SECOND_ROOT>]
Exits 3 when no independent volume is available."""
import os
import sys
import tempfile
from pathlib import Path

primary_device = Path(sys.argv[1]).stat().st_dev
explicit = sys.argv[2]
candidates = [explicit] if explicit else ["/dev/shm", tempfile.gettempdir()]
for candidate in candidates:
    root = Path(candidate).resolve()
    if explicit:
        root.mkdir(parents=True, exist_ok=True)
    if not root.is_dir() or root.stat().st_dev == primary_device:
        continue
    second = tempfile.mkdtemp(prefix="frr-week0-snapshot-", dir=root)
    if os.stat(second).st_dev == primary_device:
        print("[week0_snapshot_tool] second-copy volume changed during setup", file=sys.stderr)
        sys.exit(3)
    print(second)
    break
else:
    print("[week0_snapshot_tool] no independent second-copy volume; set W0_SECOND_ROOT", file=sys.stderr)
    sys.exit(3)
