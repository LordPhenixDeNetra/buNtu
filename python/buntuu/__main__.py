"""``python -m buntuu`` et la commande ``buntu`` : lance le binaire embarqué avec les mêmes
arguments (par exemple ``buntu serve --config buntu.toml``)."""

from __future__ import annotations

import os
import subprocess
import sys

from . import binary_path


def main() -> None:
    binary = str(binary_path())
    arguments = sys.argv[1:]
    if sys.platform == "win32":
        # Pas de `exec` sous Windows : on relaie le code de sortie.
        sys.exit(subprocess.call([binary, *arguments]))
    os.execv(binary, [binary, *arguments])


if __name__ == "__main__":
    main()
