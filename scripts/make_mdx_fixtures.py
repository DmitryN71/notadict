"""Creates the MDict test files. Needs: pip install mdict-utils python-lzo

The files are written by an independent implementation, so the tests check our
reader against the format and not against itself.
"""
import pathlib, sys
import lzo
from mdict_utils.base import writemdict

writemdict.lzo, writemdict.HAVE_LZO = lzo, True
out = pathlib.Path(__file__).parent.parent / "crates/core/tests/fixtures/mdx"
out.mkdir(parents=True, exist_ok=True)

words = {f"word{i:04}": f"<b>article {i}</b> " + "text " * (i % 50) for i in range(3000)}
words |= {"naïve": "<link rel=stylesheet href=s.css><img src=\"/img/dot.png\">", "naive": "@@@LINK=naïve\r\n",
          "loop": "@@@LINK=loop", "кот": "cat", "colour": "<a href=\"sound://uk/c.mp3\">play</a>"}
files = {"\\s.css": b"b{background:url(img/dot.png)}", "\\img\\dot.png": b"\x89PNG fake", "\\uk\\c.mp3": b"ID3 fake"}


def save(name, data, **kw):
    with open(out / name, "wb") as f:
        writemdict.MDictWriter(data, title=name.split(".")[0], description="", **kw).write(f)


save("plain.mdx", words)
save("plain.mdd", files, is_mdd=True)
save("encrypted.mdx", words, encrypt_index=True)
save("encrypted.mdd", files, is_mdd=True, encrypt_index=True)
save("utf16.mdx", words, encoding="utf16")
save("old_lzo.mdx", words, version="1.2", compression_type=1)
save("old_lzo.mdd", files, is_mdd=True, version="1.2", compression_type=1)
