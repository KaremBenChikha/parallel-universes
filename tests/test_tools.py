import json, pathlib, shutil, subprocess, sys, tempfile, unittest
from tools.lead import clean

ROOT = pathlib.Path(__file__).resolve().parent.parent


class Lead(unittest.TestCase):
    def test_good_answer_is_kept(self):
        self.assertEqual(clean(10, "Sure:\n10\tAru=Teach: the  young\tBenn=raid: now", ["Aru", "Benn"]), "10\tAru=teach: the young\tBenn=raid: now")

    def test_missing_valley_is_refused(self):
        with self.assertRaises(ValueError):
            clean(10, "10\tAru=teach: x", ["Aru", "Benn"])


class Site(unittest.TestCase):
    def build(self, pad=0):
        d = pathlib.Path(self.enterContext(tempfile.TemporaryDirectory()))
        (d / "tools").mkdir(), (d / "results").mkdir()
        shutil.copy(ROOT / "tools/site.py", d / "tools")
        r = dict(id="x", name="X", change="c", guess="g", made=1, years=10, pairs=5, control="C", predict=[["craft", "up", "right"]],
                 metrics=[["craft", 10, 20, 10, 1], ["wars", 10, 10.1, .1, .01]], pad="a" * pad)
        (d / "results/x.json").write_text(json.dumps(r))
        p = subprocess.run([sys.executable, "-I", d / "tools/site.py"], capture_output=True, text=True)
        return d, p

    def test_index_has_verdict_and_biggest_real_effect(self):
        d, p = self.build()
        self.assertEqual(p.returncode, 0, p.stderr)
        row = json.loads((d / "site/data/index.json").read_text())[0]
        self.assertEqual((row["predict"][0][2], [m[0] for m in row["top"]]), ("right", ["craft"]))

    def test_too_big_is_an_error_not_silence(self):
        self.assertNotEqual(self.build(2_200_000)[1].returncode, 0)
