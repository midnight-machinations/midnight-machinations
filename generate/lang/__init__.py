
import sys
import os
sys.path.append(os.path.abspath('../..'))

from generate import PROJECT_ROOT

CLIENT_LANG_ROOT = f"{PROJECT_ROOT}/client/src/resources/lang"
ENGLISH_LANG_FILE_PATH = f"{CLIENT_LANG_ROOT}/en_us.json"

import re
from typing import Callable

# `{\N|form:text|form:text...}`: a plural block (see formatLangString in client/src/game/lang.tsx)
PLURAL_BLOCK = re.compile(r"\{\\(\d+)((?:\|[^|{}]*)+)\}")


def transform_lang_text(value: str, transform: Callable[[str], str]) -> str:
    """Applies `transform` to the text of a lang string, but not to the
    plural-form names in its plural blocks, so the result still works."""
    out = []
    position = 0
    for block in PLURAL_BLOCK.finditer(value):
        out.append(transform(value[position:block.start()]))
        out.append("{\\" + block.group(1))
        for form in block.group(2)[1:].split("|"):
            name, colon, text = form.partition(":")
            out.append("|" + name + colon + transform(text) if colon else "|" + transform(form))
        out.append("}")
        position = block.end()
    out.append(transform(value[position:]))
    return "".join(out)