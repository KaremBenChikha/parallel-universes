/* Rebuild of the model from MODEL.md alone.
   Usage: rebuild <abelian|ordered> <swap> <first_seed> <n_histories> [writing on|off] [books on|off] */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define NV 6
#define NC 4
#define NR 10
#define MAXP 6000
#define NM 12
enum { FOOD, HEAL, SHELTER, POWER };
enum { EXPLORE, TEACH, TRADE, RAID, WRITE, SETTLE, NACT };

typedef struct { uint64_t s; } Rng;
static uint64_t next(Rng *r) {
    uint64_t z = (r->s += 0x9E3779B97F4A7C15ULL);
    z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
    z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
    return z ^ (z >> 31);
}
static double U(Rng *r) { return (next(r) >> 11) * (1.0 / 9007199254740992.0); }
static int below(Rng *r, int n) { return (int)(U(r) * n); }
static double N(Rng *r, double m, double s) {
    double u = 1.0 - U(r), v = U(r);
    return m + s * sqrt(-2.0 * log(u)) * cos(2.0 * 3.14159265358979323846 * v);
}

typedef struct { uint8_t a, b, c, d; } Rec;
typedef struct {
    int id, age, dead;
    double curious, careful, kind, bold;
    int len[NC];
    Rec r[NC][NR];
} Person;
typedef struct {
    Person *p; int n;
    double soil, memory, hunger, bonus;
    int writes, policy, leader; /* leader = person id, -1 none */
    int lv[NC];
    Person book; /* only len[] and r[][] are used */
    Rng rng;
} Valley;

static int LAW[6][6];
static double SWAP;
static int WRITING = 1, BOOKS = 1;
static const double SUBST = 0.004;
static int target[NC][NR][2];
static Valley V[NV];
static Rng world;
static int next_id;
static double M[NM];
enum { POP, VALLEYS, SCRIPTS, PEAK, CRAFT, DISC, REPAIRS, LOSSES, ACC, ACCD, WARS, WARD };
static const char *MNAME[NM] = {"pop","valleys","scripts","peak","craft","discoveries","repairs",
    "losses","accidents","accident_deaths","wars","war_deaths"};

static void build_law(int ordered) {
    static const int perm[6][3] = {{0,1,2},{0,2,1},{1,0,2},{1,2,0},{2,0,1},{2,1,0}};
    for (int a = 0; a < 6; a++)
        for (int b = 0; b < 6; b++) {
            if (!ordered) { LAW[a][b] = (a + b) % 6; continue; }
            int c[3];
            for (int i = 0; i < 3; i++) c[i] = perm[a][perm[b][i]]; /* first b, then a */
            for (int k = 0; k < 6; k++)
                if (!memcmp(c, perm[k], sizeof c)) LAW[a][b] = k;
        }
}
static int works(Rec r, int craft, int place) {
    return LAW[r.a][r.b] == target[craft][place][0] && LAW[r.c][r.d] == target[craft][place][1];
}
static int level(const Person *p, int c) {
    int i = 0;
    while (i < p->len[c] && works(p->r[c][i], c, i)) i++;
    return i;
}
static void new_person(Person *p, int age, Rng *g) {
    memset(p, 0, sizeof *p);
    p->id = next_id++;
    p->age = age;
    p->curious = (below(g, 16) + 0.5) / 16;
    p->careful = (below(g, 16) + 0.5) / 16;
    p->kind = (below(g, 16) + 0.5) / 16;
    p->bold = (below(g, 16) + 0.5) / 16;
}

/* copy craft c of src into dst with errors */
static void copy_craft(Person *dst, const Person *src, int c, double f, Rng *g) {
    int len = src->len[c];
    for (int i = 0; i < len; i++) {
        uint8_t m[4] = {src->r[c][i].a, src->r[c][i].b, src->r[c][i].c, src->r[c][i].d};
        for (int k = 0; k < 4; k += 2) {
            if (U(g) < SWAP * f) { uint8_t t = m[k]; m[k] = m[k+1]; m[k+1] = t; }
            if (U(g) < SUBST * f) m[k] = (uint8_t)below(g, 6);
        }
        dst->r[c][i] = (Rec){m[0], m[1], m[2], m[3]};
    }
    dst->len[c] = len;
}

/* draw k of the n entries of idx, without replacement, into the front in random order */
static void draw(int *idx, int n, int k, Rng *g) {
    for (int i = 0; i < k; i++) {
        int j = i + below(g, n - i);
        int t = idx[i]; idx[i] = idx[j]; idx[j] = t;
    }
}
static int adults_of(const Valley *v, int *idx) {
    int n = 0;
    for (int i = 0; i < v->n; i++) if (v->p[i].age >= 16) idx[n++] = i;
    return n;
}

static void stock(Valley *v) {
    int lost = 0;
    for (int c = 0; c < NC; c++) {
        int best = 0;
        for (int i = 0; i < v->n; i++)
            if (v->p[i].age >= 16) { int l = level(&v->p[i], c); if (l > best) best = l; }
        if (best < v->lv[c]) lost++;
        v->lv[c] = best;
    }
    M[LOSSES] += lost;
    v->memory = (v->memory + lost) * 0.985;
    if (v->leader >= 0) {
        int found = 0;
        for (int i = 0; i < v->n; i++) if (v->p[i].id == v->leader) { found = 1; break; }
        if (!found) v->leader = -1;
    }
    if (v->n == 0) { v->writes = 0; v->memory = 0; memset(&v->book, 0, sizeof v->book); }
}

/* 7.13: end of the year, after stock-taking */
static void update_books(Valley *v) {
    if (!BOOKS || !v->writes) return;
    for (int c = 0; c < NC; c++) {
        if (v->lv[c] <= level(&v->book, c)) continue;
        for (int i = 0; i < v->n; i++) {
            if (v->p[i].age < 16 || level(&v->p[i], c) != v->lv[c]) continue;
            Person text;
            memset(&text, 0, sizeof text);
            copy_craft(&text, &v->p[i], c, 0.25, &v->rng);
            if (level(&text, c) > level(&v->book, c)) {
                v->book.len[c] = text.len[c];
                memcpy(v->book.r[c], text.r[c], sizeof text.r[c]);
            }
            break;
        }
    }
}

static void accident(Valley *v, int size_level) {
    static int idx[MAXP];
    Rng *g = &v->rng;
    int living = 0;
    for (int i = 0; i < v->n; i++) if (!v->p[i].dead) idx[living++] = i;
    int k = 1 + below(g, 3 * size_level);
    if (k > living / 2) k = living / 2;
    draw(idx, living, k, g);
    for (int i = 0; i < k; i++) v->p[idx[i]].dead = 1;
    v->soil *= 0.85;
    M[ACC] += 1;
    M[ACCD] += k;
}

static void live_year(Valley *v, double W) {
    static Person born[MAXP];
    static int idx[MAXP], pick[MAXP];
    Rng *g = &v->rng;
    int size = v->n, nb = 0;

    /* harvest and soil */
    double C = W * N(g, 1, 0.1);
    double food = 40.0 * v->soil * C * (1 + 0.25 * v->lv[FOOD]) * (1 - (v->writes ? 0.08 : 0.0));
    double ratio = food * (1 + v->bonus) / size;
    v->bonus = 0;
    v->hunger = 1 - ratio > 0 ? 1 - ratio : 0;
    v->soil += ratio > 1.1 ? 0.01 : -0.004;
    if (v->soil > 1) v->soil = 1;
    if (v->soil < 0.2) v->soil = 0.2;

    /* ageing, death, birth */
    int m = 0;
    for (int i = 0; i < v->n; i++) {
        Person *p = &v->p[i];
        p->age++;
        double h = p->age < 5 ? 0.06 : p->age < 45 ? 0.007 : 0.007 * pow(1.095, p->age - 45);
        double pd = h * (1 - 0.07 * v->lv[HEAL]) + 0.22 * v->hunger;
        if (U(g) < pd) continue;
        if (p->age >= 18 && p->age <= 40) {
            double r = ratio < 1.15 ? ratio : 1.15;
            if (U(g) < 0.15 * r * (1 + 0.04 * v->lv[SHELTER])) new_person(&born[nb++], 0, g);
        }
        if (m != i) v->p[m] = *p;
        m++;
    }
    v->n = m;

    /* learning at 12 */
    int na = adults_of(v, idx);
    if (na > 0) {
        int meet = v->policy == TEACH ? 10 : 4;
        if (meet > na) meet = na;
        for (int i = 0; i < v->n; i++) {
            if (v->p[i].age != 12) continue;
            memcpy(pick, idx, na * sizeof *idx);
            draw(pick, na, meet, g);
            double f = v->writes ? 0.25 : 1.0;
            for (int c = 0; c < NC; c++) {
                int best = -1, bl = -1;
                for (int k = 0; k < meet; k++) {
                    int l = level(&v->p[pick[k]], c);
                    if (l > bl) { bl = l; best = pick[k]; }
                }
                const Person *src = &v->p[best];
                if (BOOKS && v->writes && level(&v->book, c) > bl) src = &v->book;
                copy_craft(&v->p[i], src, c, f, g);
            }
        }
    }

    /* failing recipes and experiments */
    for (int i = 0; i < v->n; i++) {
        Person *p = &v->p[i];
        if (p->age < 16) continue;
        for (int c = 0; c < NC; c++) {
            int l = level(p, c);
            if (l >= p->len[c]) continue;
            if (c == POWER && p->len[c] >= 3 && U(g) < 0.02 * (1.5 - p->careful)) {
                accident(v, p->len[c]);
                p->len[c] = l;
                continue;
            }
            if (U(g) < 0.15 * p->careful) {
                Rec r = p->r[c][l];
                if (below(g, 2) == 0) { uint8_t t = r.a; r.a = r.b; r.b = t; }
                else { uint8_t t = r.c; r.c = r.d; r.d = t; }
                if (works(r, c, l)) { p->r[c][l] = r; M[REPAIRS] += 1; }
                continue;
            }
            if (U(g) < 0.1) p->len[c] = l;
        }
        double pe = 2 * 0.01 * p->curious * (v->policy == EXPLORE ? 3 : 1);
        if (U(g) < pe) {
            int ok[NC], nok = 0;
            for (int c = 0; c < NC; c++)
                if (p->len[c] < NR && level(p, c) == p->len[c]) ok[nok++] = c;
            if (nok) {
                int c = ok[below(g, nok)];
                Rec r;
                r.a = below(g, 6); r.b = below(g, 6); r.c = below(g, 6); r.d = below(g, 6);
                int place = p->len[c];
                if (works(r, c, place)) {
                    p->r[c][place] = r; p->len[c]++; M[DISC] += 1;
                } else if (c == POWER && place >= 3 && U(g) < 0.04) {
                    accident(v, place);
                }
            }
        }
    }

    /* remove victims, add newborns, take stock */
    m = 0;
    for (int i = 0; i < v->n; i++)
        if (!v->p[i].dead) { if (m != i) v->p[m] = v->p[i]; m++; }
    v->n = m;
    if (v->n + nb > MAXP) { fprintf(stderr, "MAXP exceeded\n"); exit(1); }
    memcpy(v->p + v->n, born, nb * sizeof *born);
    v->n += nb;
    stock(v);
    update_books(v);
}

static int sumlv(const Valley *v) { return v->lv[0] + v->lv[1] + v->lv[2] + v->lv[3]; }

static void do_trade(int me) {
    static int idx[MAXP];
    Valley *v = &V[me];
    for (int c = 0; c < NC; c++) {
        int from = -1, best = -1;
        for (int d = 0; d < NV; d++)
            if (d != me && V[d].n > 0 && V[d].lv[c] > best) { best = V[d].lv[c]; from = d; }
        if (from < 0 || best <= v->lv[c]) continue;
        Valley *o = &V[from];
        int src = -1, bl = -1;
        for (int i = 0; i < o->n; i++)
            if (o->p[i].age >= 16) { int l = level(&o->p[i], c); if (l > bl) { bl = l; src = i; } }
        int na = adults_of(v, idx);
        if (src < 0 || na == 0) continue;
        Person *dst = &v->p[idx[below(&world, na)]];
        copy_craft(dst, &o->p[src], c, v->writes && o->writes ? 0.25 : 1.0, &world);
    }
}

static int war_dead(Valley *v, double pd) {
    int m = 0, before = v->n;
    for (int i = 0; i < v->n; i++)
        if (!(U(&world) < pd)) { if (m != i) v->p[m] = v->p[i]; m++; }
    v->n = m;
    return before - m;
}

static void do_raid(int me) {
    Valley *a = &V[me];
    int t = -1, best = 0;
    for (int d = 0; d < NV; d++) {
        if (d == me || V[d].n == 0) continue;
        int s = 10 * V[d].lv[POWER] + V[d].n;
        if (t < 0 || s < best) { best = s; t = d; }
    }
    Valley *b = &V[t];
    double fa = a->n * (1 + 0.3 * a->lv[POWER]) * (0.7 + 0.6 * U(&world));
    double fb = b->n * (1 + 0.3 * b->lv[POWER]) * (0.7 + 0.6 * U(&world));
    int awin = fa > fb;
    Valley *w = awin ? a : b, *l = awin ? b : a;
    int p = w->lv[POWER];
    M[WARS] += 1;
    M[WARD] += war_dead(w, 0.06 * (1 + 0.1 * p));
    M[WARD] += war_dead(l, 0.2 * (1 + 0.1 * p));
    if (p >= 7) l->soil *= 0.4;
    if (awin) a->bonus = 0.3;
    stock(a);
    stock(b);
}

static void do_settle(int me) {
    static int idx[MAXP];
    static char go[MAXP];
    Valley *v = &V[me];
    int empty[NV], ne = 0;
    for (int d = 0; d < NV; d++) if (d != me && V[d].n == 0) empty[ne++] = d;
    Valley *o = &V[empty[below(&world, ne)]];
    int k = v->n / 3;
    for (int i = 0; i < v->n; i++) { idx[i] = i; go[i] = 0; }
    draw(idx, v->n, k, &world);
    for (int i = 0; i < k; i++) go[idx[i]] = 1;
    int m = 0;
    o->n = 0;
    for (int i = 0; i < v->n; i++) {
        if (go[i]) o->p[o->n++] = v->p[i];
        else { if (m != i) v->p[m] = v->p[i]; m++; }
    }
    v->n = m;
    o->writes = v->writes;
    o->leader = -1;
    memset(&o->book, 0, sizeof o->book);
    memset(o->lv, 0, sizeof o->lv);
    stock(v);
    stock(o);
}

static void council(int me) {
    static int idx[MAXP];
    Valley *v = &V[me];
    if (v->n == 0) return;
    int na = adults_of(v, idx);
    if (na == 0) return;
    Person *ld = NULL;
    if (v->leader >= 0)
        for (int i = 0; i < v->n; i++) if (v->p[i].id == v->leader) { ld = &v->p[i]; break; }
    if (!ld) {
        int k = na < 5 ? na : 5;
        draw(idx, na, k, &world);
        double best = -1;
        for (int i = 0; i < k; i++) {
            Person *q = &v->p[idx[i]];
            double s = q->bold + q->kind + q->age / 60.0;
            if (s > best) { best = s; ld = q; }
        }
        v->leader = ld->id;
    }
    double cu = ld->curious, ca = ld->careful, ki = ld->kind, bo = ld->bold;
    double mem = round(v->memory);
    int K = sumlv(v);
    int has_n = 0, higher = 0, has_empty = 0;
    for (int d = 0; d < NV; d++) {
        if (d == me) continue;
        if (V[d].n > 0) { has_n = 1; if (sumlv(&V[d]) > K) higher = 1; }
        else has_empty = 1;
    }
    double score[NACT]; int ok[NACT] = {0};
    ok[EXPLORE] = 1; score[EXPLORE] = 0.35 + 0.7 * cu;
    ok[TEACH] = 1; score[TEACH] = 0.3 + 0.6 * ki + 0.15 * mem;
    ok[TRADE] = has_n; score[TRADE] = 0.3 + 0.3 * ki + 0.3 * cu + (higher ? 0.2 : 0);
    ok[RAID] = has_n; score[RAID] = -0.4 + 0.9 * bo + 1.2 * v->hunger - 0.4 * ki;
    ok[WRITE] = WRITING && !v->writes && K >= 3; score[WRITE] = -0.1 + 0.6 * ca + 0.22 * mem;
    ok[SETTLE] = has_empty && v->n >= 30;
    score[SETTLE] = 0.2 + 0.5 * bo + 0.8 * (v->n / 100.0 < 1 ? v->n / 100.0 : 1);
    int act = -1; double best = 0;
    for (int a = 0; a < NACT; a++) {
        if (!ok[a]) continue;
        double s = score[a] + N(&world, 0, 0.15);
        if (act < 0 || s > best) { best = s; act = a; }
    }
    v->policy = act;
    if (act == TRADE) do_trade(me);
    else if (act == RAID) do_raid(me);
    else if (act == WRITE) v->writes = 1;
    else if (act == SETTLE) do_settle(me);
}

static void history(uint64_t seed) {
    memset(M, 0, sizeof M);
    next_id = 0;
    Rng base = {seed};
    world.s = next(&base);
    for (int c = 0; c < NC; c++)
        for (int i = 0; i < NR; i++) {
            target[c][i][0] = below(&world, 6);
            target[c][i][1] = below(&world, 6);
        }
    for (int i = 0; i < NV; i++) {
        Valley *v = &V[i];
        v->rng.s = next(&base);
        v->n = 20;
        v->soil = 1; v->memory = v->hunger = v->bonus = 0;
        v->writes = 0; v->policy = EXPLORE; v->leader = -1;
        memset(v->lv, 0, sizeof v->lv);
        memset(&v->book, 0, sizeof v->book);
        for (int k = 0; k < 20; k++) {
            int age = 5 + below(&v->rng, 35);
            new_person(&v->p[k], age, &v->rng);
        }
    }
    for (int year = 1; year <= 1000; year++) {
        double W = N(&world, 1, 0.08);
        if (U(&world) < 0.025) W *= 0.6;
        for (int i = 0; i < NV; i++) if (V[i].n > 0) live_year(&V[i], W);
        if (year % 10 == 0) for (int i = 0; i < NV; i++) council(i);
        int tot = 0;
        for (int i = 0; i < NV; i++) tot += V[i].n;
        if (tot > M[PEAK]) M[PEAK] = tot;
        if (tot == 0) break;
    }
    for (int i = 0; i < NV; i++) {
        M[POP] += V[i].n;
        M[VALLEYS] += V[i].n > 0;
        M[SCRIPTS] += V[i].writes;
        M[CRAFT] += sumlv(&V[i]) / (double)NV;
    }
}

int main(int argc, char **argv) {
    if (argc < 5 || argc > 7 || (strcmp(argv[1], "abelian") && strcmp(argv[1], "ordered")) ||
        (argc > 5 && strcmp(argv[5], "on") && strcmp(argv[5], "off")) ||
        (argc > 6 && strcmp(argv[6], "on") && strcmp(argv[6], "off"))) {
        fprintf(stderr, "usage: %s abelian|ordered swap first_seed n [writing on|off] [books on|off]\n", argv[0]);
        return 1;
    }
    build_law(!strcmp(argv[1], "ordered"));
    SWAP = atof(argv[2]);
    if (argc > 5) WRITING = !strcmp(argv[5], "on");
    if (argc > 6) BOOKS = !strcmp(argv[6], "on");
    uint64_t first = strtoull(argv[3], 0, 10);
    int n = atoi(argv[4]);
    for (int i = 0; i < NV; i++) V[i].p = malloc(MAXP * sizeof(Person));
    double sum[NM] = {0}, sq[NM] = {0};
    for (int h = 0; h < n; h++) {
        history(first + h);
        for (int k = 0; k < NM; k++) { sum[k] += M[k]; sq[k] += M[k] * M[k]; }
    }
    printf("%s swap %s seeds %llu..%llu%s\n", argv[1], argv[2], (unsigned long long)first,
           (unsigned long long)(first + n - 1), WRITING ? "" : " writing off");
    for (int k = 0; k < NM; k++) {
        double mean = sum[k] / n;
        double var = n > 1 ? (sq[k] - n * mean * mean) / (n - 1) : 0;
        printf("%-16s %12.3f  +- %.3f\n", MNAME[k], mean, 1.96 * sqrt(var > 0 ? var : 0) / sqrt(n));
    }
    return 0;
}
