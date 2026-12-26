"""Export the reviewed BDX-0053 roster for the browser and native recorder.

Markdown is only checked against the bounded inventory. All tokens and file
roles come from the reviewed examples, including shell helper expansions.
"""

from hashlib import sha256
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "e2e/lib"))

from readme_commands import EXAMPLES, inventory, validate
from readme_simulations import INPUTS, OUTPUTS, prepared, published


def roster(markdown):
    locations = inventory(markdown)
    cases, files, producers = [], {}, {}
    for case in EXAMPLES:
        validate(case)
        inputs, outputs = [], []
        for flag, path in zip(case.argv, case.argv[1:]):
            if flag in INPUTS:
                inputs.append(path)
                if flag == "--resume":
                    if not case.previous or producers.get(case.previous) != path:
                        raise ValueError(f"{case.name} has no matching earlier checkpoint")
                elif path not in files:
                    files[path] = prepared(path).decode("utf-8")
            elif flag in OUTPUTS:
                output = published(case, flag).relative_to(case.name + "-runs").as_posix()
                outputs.append(output)
                if flag in ("--checkpoint", "--checkpoint-dir"):
                    producers[case.name] = output
        cases.append(dict(id=case.name, line=locations[case.name], example=case.text,
                          binary=case.binary, argv=case.argv, expected=case.code,
                          inputs=inputs, outputs=outputs, previous=case.previous or None))
    return dict(occurrences=cases, files=files)


if __name__ == "__main__":
    readme = (ROOT / "README.md").read_bytes()
    print(json.dumps(dict(readme=dict(path="README.md", bytes=len(readme),
                                     sha256=sha256(readme).hexdigest()),
                          **roster(readme.decode("utf-8"))), separators=(",", ":")))
