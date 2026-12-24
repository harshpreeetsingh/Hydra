import subprocess
import sys
import tempfile
from pathlib import Path

binary = Path(sys.argv[1]).resolve()


def reject(message, *args):
    result = subprocess.run(
        [binary, *args], cwd=work, input="", capture_output=True, text=True, timeout=10
    )
    assert result.returncode == 1, result
    assert message in result.stderr, result.stderr


with tempfile.TemporaryDirectory() as work:
    reject('no prompts', 'model', '127.0.0.1:1')
