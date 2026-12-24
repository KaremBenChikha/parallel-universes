"""One universe: six valleys, individual people, one tick per year.

A craft level is a stage made of two ordered pairs of materials that must hit two hidden targets
(chance 1/36 for a blind try). Recipes live in people's heads and are copied to children with errors.
"""
import random
from .physics import LAWS, MATERIALS

DOMAINS = ("food", "healing", "shelter", "power")
VALLEYS = ("Aru", "Benn", "Cald", "Dovi", "Esk", "Fenn")
MAX_LEVEL = 10
P = dict(swap=0.03, substitute=0.004, script_factor=0.25, script_cost=0.08, experiment=0.01,
         land=40, founders=20, council=10)
SYL = "ka lo mi ren tas vi oru sel dan ne ya kor him ul be sha".split()


def choose(leader, view, rng):
    """The soul. Rule-based for now: persona + situation -> (decision, reason).
    An LLM can replace this function; it sees the same view and must return one of view['options']."""
    s = {"explore": .35 + leader.curious * .7,
         "teach": .3 + leader.kind * .6 + .15 * view["losses"],
         "trade": .3 + leader.kind * .3 + leader.curious * .3 + .2 * view["neighbour_ahead"],
         "script": -.1 + leader.careful * .6 + .22 * view["losses"],
         "raid": -.4 + leader.bold * .9 + 1.2 * view["hunger"] - leader.kind * .4,
         "settle": .2 + leader.bold * .5 + .8 * view["crowding"]}
    pick = max(view["options"], key=lambda o: s[o] + rng.gauss(0, .15))
    why = {"explore": "curiosity won", "teach": "the young must know more",
           "trade": "the neighbours know things we do not", "settle": "an empty valley is waiting",
           "script": f"{view['losses']} crafts were forgotten in recent memory",
           "raid": "the stores are empty" if view["hunger"] > .1 else "they looked weak"}[pick]
    return pick, why


class Person:
    __slots__ = ("name", "age", "curious", "careful", "kind", "bold", "know", "lvl")

    def __init__(self, rng, age=0):
        self.name = "".join(rng.sample(SYL, 2)).capitalize()
        self.age = age
        self.curious, self.careful, self.kind, self.bold = (rng.random() for _ in range(4))
        self.know = [[], [], [], []]
        self.lvl = [0, 0, 0, 0]


class Village:
    def __init__(self, name):
        self.name, self.people, self.soil = name, [], 1.0
        self.script, self.policy, self.leader = False, "explore", None
        self.levels, self.losses, self.hunger, self.bonus = [0] * 4, 0.0, 0.0, 0.0


class Universe:
    def __init__(self, law, seed, choose=choose, **over):
        self.p = {**P, **over}
        self.law, self.t, self.seed, self.choose = law, LAWS[law], seed, choose
        self.rng = r = random.Random(seed)
        self.year = 0
        self.targets = [[(r.randrange(6), r.randrange(6)) for _ in range(MAX_LEVEL)] for _ in DOMAINS]
        self.v = [Village(n) for n in VALLEYS]
        for v in self.v:
            v.people = [Person(r, r.randrange(5, 40)) for _ in range(self.p["founders"])]
        self.events, self.frames = [], []
        self.stat = dict(discoveries=0, losses=0, accidents=0, accident_deaths=0, wars=0, war_deaths=0,
                         births=0, repairs=0, peak=0)
        self.best_ever = [0] * 4

    def log(self, kind, v, text, weight=1):
        self.events.append(dict(y=self.year, k=kind, v=v.name, t=text, w=weight))

    def works(self, d, i, stage):
        return tuple(self.t[a][b] for a, b in stage) == self.targets[d][i]

    def measure(self, q, d):
        n = 0
        for i, s in enumerate(q.know[d]):
            if not self.works(d, i, s):
                break
            n += 1
        q.lvl[d] = n

    def copy(self, src, dst, d, script):
        r, k = self.rng, self.p["script_factor"] if script else 1
        out = []
        for stage in src.know[d]:
            new = []
            for a, b in stage:
                if r.random() < self.p["swap"] * k:
                    a, b = b, a
                if r.random() < self.p["substitute"] * k:
                    a = r.randrange(6)
                new.append((a, b))
            out.append(tuple(new))
        dst.know[d] = out
        self.measure(dst, d)

    def accident(self, v, level, who):
        r, n = self.rng, min(len(v.people) // 2, self.rng.randint(1, 3 * level))
        for q in r.sample(v.people, n):
            v.people.remove(q)
        v.soil *= .85
        self.stat["accidents"] += 1
        self.stat["accident_deaths"] += n
        self.log("accident", v, f"{who.name} joined power stones in the wrong order or kind. {n} died.", 2)

    def step(self):
        self.year += 1
        r = self.rng
        world = r.gauss(1, .08)
        if r.random() < .025:
            world *= .6
            self.log("drought", max(self.v, key=lambda v: len(v.people)), "A dry year in every valley.", 1)
        for v in self.v:
            if v.people:
                self.live(v, world * r.gauss(1, .1))
        if self.year % self.p["council"] == 0:
            for v in self.v:
                if v.people:
                    self.council(v)
        pop = sum(len(v.people) for v in self.v)
        self.stat["peak"] = max(self.stat["peak"], pop)
        return pop

    def live(self, v, climate):
        r, L = self.rng, v.levels
        cap = self.p["land"] * v.soil * climate * (1 + .25 * L[0]) * (1 - self.p["script_cost"] * v.script)
        ratio = (cap * (1 + v.bonus)) / len(v.people)
        v.bonus = 0
        v.hunger = max(0.0, 1 - ratio)
        v.soil = max(.2, min(1, v.soil + (.01 if ratio > 1.1 else -.004)))
        alive = []
        for q in v.people:
            q.age += 1
            h = .06 if q.age < 5 else .007 if q.age < 45 else .007 * 1.095 ** (q.age - 45)
            h = h * (1 - .07 * L[1]) + v.hunger * .22
            if r.random() >= h:
                alive.append(q)
        v.people = alive
        fertile = sum(18 <= q.age <= 40 for q in alive)
        rate = .15 * max(0, min(1.15, ratio)) * (1 + .04 * L[2])
        kids = sum(r.random() < rate for _ in range(fertile))
        self.stat["births"] += kids
        adults = [q for q in alive if q.age >= 16]
        for q in alive:
            if q.age == 12 and adults:
                pool = r.sample(adults, min(len(adults), 10 if v.policy == "teach" else 4))
                for d in range(4):
                    self.copy(max(pool, key=lambda a: a.lvl[d]), q, d, v.script)
        for q in adults:
            for d in range(4):
                n = len(q.know[d])
                if q.lvl[d] < n:
                    self.mend(v, q, d)
            if r.random() < self.p["experiment"] * q.curious * 2 * (3 if v.policy == "explore" else 1):
                self.experiment(v, q)
        v.people += [Person(r) for _ in range(kids)]
        self.take_stock(v)

    def mend(self, v, q, d):
        r, i = self.rng, q.lvl[d]
        if d == 3 and len(q.know[d]) >= 3 and r.random() < .02 * (1.5 - q.careful):
            self.accident(v, len(q.know[d]), q)
            q.know[d] = q.know[d][:i]
        elif r.random() < .15 * q.careful:
            stage = list(q.know[d][i])
            j = r.randrange(2)
            stage[j] = stage[j][::-1]
            if self.works(d, i, tuple(stage)):
                q.know[d][i] = tuple(stage)
                self.measure(q, d)
                self.stat["repairs"] += 1
        elif r.random() < .1:
            q.know[d] = q.know[d][:i]

    def experiment(self, v, q):
        r = self.rng
        open_ = [d for d in range(4) if q.lvl[d] == len(q.know[d]) < MAX_LEVEL]
        if not open_:
            return
        d = r.choice(open_)
        i = q.lvl[d]
        stage = tuple((r.randrange(6), r.randrange(6)) for _ in range(2))
        if self.works(d, i, stage):
            q.know[d].append(stage)
            q.lvl[d] += 1
            self.stat["discoveries"] += 1
            if q.lvl[d] > self.best_ever[d]:
                self.best_ever[d] = q.lvl[d]
                a, b = stage[0]
                self.log("discovery", v, f"{q.name} found {DOMAINS[d]} level {q.lvl[d]}: {MATERIALS[a]} "
                         f"then {MATERIALS[b]}. First in the world.", 2)
        elif d == 3 and i >= 3 and r.random() < .04:
            self.accident(v, i, q)

    def take_stock(self, v):
        adults = [q for q in v.people if q.age >= 16]
        for d in range(4):
            now = max((q.lvl[d] for q in adults), default=0)
            if now < v.levels[d]:
                self.stat["losses"] += 1
                v.losses += 1
                self.log("loss", v, f"{DOMAINS[d].capitalize()} fell from level {v.levels[d]} to {now}: "
                         "the last person who could do it is gone.", 1)
            v.levels[d] = now
        v.losses *= .985
        if not v.people:
            v.script, v.leader, v.losses = False, None, 0
            self.log("collapse", v, f"{v.name} is empty.", 3)

    def council(self, v):
        r = self.rng
        adults = [q for q in v.people if q.age >= 16]
        if not adults:
            return
        if v.leader not in v.people:
            v.leader = max(r.sample(adults, min(5, len(adults))), key=lambda q: q.bold + q.kind + q.age / 60)
        others = [o for o in self.v if o is not v and o.people]
        empty = [o for o in self.v if not o.people]
        options = ["explore", "teach"]
        if others:
            options += ["trade", "raid"]
        if not v.script and sum(v.levels) >= 3:
            options.append("script")
        if empty and len(v.people) >= 30:
            options.append("settle")
        view = dict(year=self.year, valley=v.name, people=len(v.people), levels=dict(zip(DOMAINS, v.levels)),
                    losses=round(v.losses), hunger=v.hunger, script=v.script, options=options,
                    crowding=min(1, len(v.people) / 100),
                    neighbour_ahead=max((sum(o.levels) - sum(v.levels) for o in others), default=0) > 0)
        pick, why = self.choose(v.leader, view, r)
        if pick not in options:
            pick, why = "teach", "no clear answer, so they taught"
        changed, v.policy = pick != v.policy, pick
        if pick == "script":
            v.script = True
            self.log("script", v, f"{v.leader.name} orders that recipes be written down: {why}.", 3)
        elif pick == "raid":
            self.raid(v, min(others, key=lambda o: o.levels[3] * 10 + len(o.people)), why)
        elif pick == "settle":
            o = r.choice(empty)
            go = r.sample(v.people, len(v.people) // 3)
            ids = set(map(id, go))
            v.people = [q for q in v.people if id(q) not in ids]
            o.people, o.script, o.levels = go, v.script, [0] * 4
            self.take_stock(v)
            self.take_stock(o)
            self.log("settle", v, f"{v.leader.name} sends {len(go)} people to {o.name}: {why}.", 2)
        elif pick == "trade":
            for d in range(4):
                o = max(others, key=lambda o: o.levels[d])
                if o.levels[d] > v.levels[d]:
                    src = max((q for q in o.people if q.age >= 16), key=lambda q: q.lvl[d])
                    self.copy(src, r.choice(adults), d, v.script and o.script)
        if changed and pick in ("explore", "teach", "trade"):
            self.log("decision", v, f"{v.leader.name} chooses to {pick}: {why}.", 0)

    def raid(self, v, o, why):
        r = self.rng
        a, b = (len(x.people) * (1 + .3 * x.levels[3]) * r.uniform(.7, 1.3) for x in (v, o))
        win, lose = (v, o) if a > b else (o, v)
        dead = 0
        for x, f in ((win, .06), (lose, .2)):
            f *= 1 + .1 * win.levels[3]
            keep = [q for q in x.people if r.random() > f]
            dead += len(x.people) - len(keep)
            x.people = keep
        if win.levels[3] >= 7:
            lose.soil *= .4
        if win is v:
            v.bonus = .3
        self.stat["wars"] += 1
        self.stat["war_deaths"] += dead
        self.log("war", v, f"{v.leader.name} raids {o.name}: {why}. {win.name} wins, {dead} die.", 2)
        self.take_stock(v)
        self.take_stock(o)

    def frame(self):
        self.frames.append([self.year, [[len(v.people), *v.levels, round(v.soil, 2), int(v.script), v.policy,
                                         v.leader.name if v.leader else ""] for v in self.v]])

    def run(self, years=600, every=5):
        self.frame()
        extinct = None
        for _ in range(years):
            if self.step() == 0:
                extinct = self.year
                self.frame()
                break
            if self.year % every == 0:
                self.frame()
        live = [v for v in self.v if v.people]
        return dict(law=self.law, seed=self.seed, years=self.year, extinct=extinct,
                    pop=sum(len(v.people) for v in self.v), valleys=len(live),
                    craft=sum(sum(v.levels) for v in live) / 6,
                    script_year=next((e["y"] for e in self.events if e["k"] == "script"), None),
                    scripts=sum(v.script for v in live), **self.stat)
