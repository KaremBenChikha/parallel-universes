import random, unittest
from universe.physics import LAWS, is_group, commuting_fraction
from universe.sim import MAX_LEVEL, Universe, Person


class Physics(unittest.TestCase):
    def test_both_laws_are_groups(self):
        for t in LAWS.values():
            self.assertTrue(is_group(t))

    def test_only_one_is_abelian(self):
        self.assertEqual(commuting_fraction(LAWS["abelian"]), 1)
        self.assertEqual(commuting_fraction(LAWS["ordered"]), .5)

    def test_blind_luck_is_equal(self):
        for t in LAWS.values():
            flat = [x for row in t for x in row]
            self.assertEqual([flat.count(g) for g in range(6)], [6] * 6)


class World(unittest.TestCase):
    def test_same_seed_same_history(self):
        a, b = Universe("ordered", 3), Universe("ordered", 3)
        self.assertEqual(a.run(120), b.run(120))
        self.assertEqual(a.events, b.events)

    def broken_by_swaps(self, law):
        u = Universe(law, 5, swap=1.0, substitute=0.0)
        src, dst, bad = Person(random.Random(1)), Person(random.Random(2)), 0
        for _ in range(500):
            stage = tuple((u.rng.randrange(6), u.rng.randrange(6)) for _ in range(2))
            u.targets[0][0] = tuple(u.t[a][b] for a, b in stage)
            src.know[0] = [stage]
            u.copy(src, dst, 0, False)
            bad += dst.lvl[0] == 0
        return bad / 500

    def test_swaps_harm_only_the_ordered_universe(self):
        self.assertEqual(self.broken_by_swaps("abelian"), 0)
        self.assertAlmostEqual(self.broken_by_swaps("ordered"), .75, delta=.07)

    def test_bad_answer_from_a_soul_is_survivable(self):
        Universe("ordered", 2, choose=lambda *a: ("fly to the moon", "why not")).run(60)

    def test_counts_never_negative_and_levels_bounded(self):
        u = Universe("ordered", 4)
        u.run(200)
        for _, vs in u.frames:
            for f in vs:
                self.assertGreaterEqual(f[0], 0)
                self.assertTrue(all(0 <= x <= MAX_LEVEL for x in f[1:5]))


if __name__ == "__main__":
    unittest.main()
