// Fast loops for forge.py: noise, atlas rasteriser and ray queries. No libraries beyond libc.
#include <math.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
typedef float f;
typedef struct { f x, y, z; } v3;
static inline v3 V(f x, f y, f z) { return (v3){x, y, z}; }
static inline v3 add(v3 a, v3 b) { return V(a.x+b.x, a.y+b.y, a.z+b.z); }
static inline v3 sub(v3 a, v3 b) { return V(a.x-b.x, a.y-b.y, a.z-b.z); }
static inline v3 mul(v3 a, f s) { return V(a.x*s, a.y*s, a.z*s); }
static inline v3 had(v3 a, v3 b) { return V(a.x*b.x, a.y*b.y, a.z*b.z); }
static inline f dot(v3 a, v3 b) { return a.x*b.x+a.y*b.y+a.z*b.z; }
static inline v3 cross(v3 a, v3 b) { return V(a.y*b.z-a.z*b.y, a.z*b.x-a.x*b.z, a.x*b.y-a.y*b.x); }
static inline v3 norm(v3 a) { f l = sqrtf(dot(a, a)); return l > 1e-20f ? mul(a, 1/l) : V(0, 0, 1); }

// ---- noise
static inline uint32_t hash3(int x, int y, int z) {
  uint32_t h = (uint32_t)x*73856093u ^ (uint32_t)y*19349663u ^ (uint32_t)z*83492791u;
  h ^= h >> 13; h *= 0x5bd1e995u; h ^= h >> 15; h *= 0x27d4eb2du; h ^= h >> 13;
  return h;
}
static inline f grad(uint32_t h, f x, f y, f z) {
  h &= 15;
  f u = h < 8 ? x : y, v = h < 4 ? y : (h == 12 || h == 14 ? x : z);
  return ((h & 1) ? -u : u)+((h & 2) ? -v : v);
}
static f perlin(f x, f y, f z) {
  f fx = floorf(x), fy = floorf(y), fz = floorf(z);
  int X = (int)fx, Y = (int)fy, Z = (int)fz;
  x -= fx; y -= fy; z -= fz;
  f u = x*x*x*(x*(x*6-15)+10), v = y*y*y*(y*(y*6-15)+10), w = z*z*z*(z*(z*6-15)+10);
#define G(a, b, c) grad(hash3(X+a, Y+b, Z+c), x-a, y-b, z-c)
#define L(t, a, b) ((a)+(t)*((b)-(a)))
  return L(w, L(v, L(u, G(0,0,0), G(1,0,0)), L(u, G(0,1,0), G(1,1,0))), L(v, L(u, G(0,0,1), G(1,0,1)), L(u, G(0,1,1), G(1,1,1))));
}
void fbm(int n, const f *p, f period, const f *st, f detail, f rough, f seed, f *out) {
#pragma omp parallel for schedule(static, 4096)
  for (int i = 0; i < n; i++) {
    f x = p[3*i]*st[0]/period+seed, y = p[3*i+1]*st[1]/period+seed*1.7f, z = p[3*i+2]*st[2]/period-seed*.6f, a = 1, s = 0, m = 0, d = detail;
    while (d > -1) {
      f k = d < 0 ? 1+d : 1;
      s += a*k*perlin(x, y, z); m += a*k;
      a *= rough; x = x*2+5.31f; y = y*2+1.73f; z = z*2+9.17f; d -= 1;
      if (m > 64) break;
    }
    out[i] = .5f+.5f*s/m;
  }
}
// kind 0: distance to the nearest point, 1: distance to the cell border, 2: a random value per cell
void voro(int n, const f *p, f period, const f *st, int kind, f *out) {
#pragma omp parallel for schedule(static, 4096)
  for (int i = 0; i < n; i++) {
    f x = p[3*i]*st[0]/period, y = p[3*i+1]*st[1]/period, z = p[3*i+2]*st[2]/period;
    int X = (int)floorf(x), Y = (int)floorf(y), Z = (int)floorf(z);
    f best = 9, id = 0; v3 br = {0};
    for (int c = -1; c < 2; c++) for (int b = -1; b < 2; b++) for (int a = -1; a < 2; a++) {
      uint32_t h = hash3(X+a, Y+b, Z+c);
      v3 q = V(X+a+(h & 1023)/1023.f-x, Y+b+((h >> 10) & 1023)/1023.f-y, Z+c+((h >> 20) & 1023)/1023.f-z);
      f d = dot(q, q);
      if (d < best) { best = d; br = q; id = (hash3(Z+c, X+a, Y+b) & 65535)/65535.f; }
    }
    if (kind == 0) { out[i] = sqrtf(best); continue; }
    if (kind == 2) { out[i] = id; continue; }
    f e = 9;
    for (int c = -1; c < 2; c++) for (int b = -1; b < 2; b++) for (int a = -1; a < 2; a++) {
      uint32_t h = hash3(X+a, Y+b, Z+c);
      v3 q = V(X+a+(h & 1023)/1023.f-x, Y+b+((h >> 10) & 1023)/1023.f-y, Z+c+((h >> 20) & 1023)/1023.f-z), d = sub(q, br);
      f l = dot(d, d);
      if (l > 1e-6f) { f t = dot(mul(add(q, br), .5f), mul(d, 1/sqrtf(l))); if (t < e) e = t; }
    }
    out[i] = e;
  }
}

// ---- atlas: write triangle attributes into every texel whose centre is covered
void raster(int px, int nt, const f *uv, const f *attr, int na, const int *id, f *out, int *ids) {
  for (int t = 0; t < nt; t++) {
    const f *u = uv+6*t;
    f x0 = u[0]*px-.5f, y0 = u[1]*px-.5f, x1 = u[2]*px-.5f, y1 = u[3]*px-.5f, x2 = u[4]*px-.5f, y2 = u[5]*px-.5f;
    f D = (x1-x0)*(y2-y0)-(x2-x0)*(y1-y0);
    if (fabsf(D) < 1e-12f) continue;
    int ax = (int)ceilf(fminf(x0, fminf(x1, x2))-.02f), bx = (int)floorf(fmaxf(x0, fmaxf(x1, x2))+.02f);
    int ay = (int)ceilf(fminf(y0, fminf(y1, y2))-.02f), by = (int)floorf(fmaxf(y0, fmaxf(y1, y2))+.02f);
    if (ax < 0) ax = 0;
    if (ay < 0) ay = 0;
    if (bx >= px) bx = px-1;
    if (by >= px) by = px-1;
    for (int y = ay; y <= by; y++) for (int x = ax; x <= bx; x++) {
      f b = ((x-x0)*(y2-y0)-(x2-x0)*(y-y0))/D, c = ((x1-x0)*(y-y0)-(x-x0)*(y1-y0))/D, a = 1-b-c;
      if (a < -1e-3f || b < -1e-3f || c < -1e-3f) continue;
      size_t k = (size_t)y*px+x;
      ids[k] = id[t];
      const f *q = attr+(size_t)3*na*t;
      for (int j = 0; j < na; j++) out[k*na+j] = a*q[j]+b*q[na+j]+c*q[2*na+j];
    }
  }
}

// ---- bounding volume hierarchy
typedef struct { f lo[3], hi[3]; int a, n; } Node;
typedef struct { v3 a, e1, e2; } Tri;
static Node *N; static Tri *T; static int *TI, nn;
static f *BB, *CC;
static void build(int k, int a, int n) {
  Node *q = N+k;
  f cl[3] = {1e30f, 1e30f, 1e30f}, ch[3] = {-1e30f, -1e30f, -1e30f};
  for (int d = 0; d < 3; d++) { q->lo[d] = 1e30f; q->hi[d] = -1e30f; }
  for (int i = a; i < a+n; i++) for (int d = 0; d < 3; d++) {
    f *b = BB+6*TI[i], c = CC[3*TI[i]+d];
    if (b[d] < q->lo[d]) q->lo[d] = b[d];
    if (b[3+d] > q->hi[d]) q->hi[d] = b[3+d];
    if (c < cl[d]) cl[d] = c;
    if (c > ch[d]) ch[d] = c;
  }
  q->a = a; q->n = n;
  if (n <= 3) return;
  f best = 1e30f; int bd = -1, bs = 0;
  enum { B = 16 };
  for (int d = 0; d < 3; d++) {
    if (ch[d]-cl[d] < 1e-9f) continue;
    f lo[B][3], hi[B][3]; int c[B] = {0};
    for (int i = 0; i < B; i++) for (int e = 0; e < 3; e++) { lo[i][e] = 1e30f; hi[i][e] = -1e30f; }
    f s = B*.9999f/(ch[d]-cl[d]);
    for (int i = a; i < a+n; i++) {
      int t = TI[i], b = (int)((CC[3*t+d]-cl[d])*s);
      c[b]++;
      for (int e = 0; e < 3; e++) { if (BB[6*t+e] < lo[b][e]) lo[b][e] = BB[6*t+e]; if (BB[6*t+3+e] > hi[b][e]) hi[b][e] = BB[6*t+3+e]; }
    }
    f ra[B]; f l[3] = {1e30f, 1e30f, 1e30f}, h[3] = {-1e30f, -1e30f, -1e30f}; int cnt = 0;
#define AREA ((h[0]-l[0])*(h[1]-l[1])+(h[1]-l[1])*(h[2]-l[2])+(h[2]-l[2])*(h[0]-l[0]))
#define GROW(i) for (int e = 0; e < 3; e++) { if (lo[i][e] < l[e]) l[e] = lo[i][e]; if (hi[i][e] > h[e]) h[e] = hi[i][e]; }
    for (int i = B-1; i > 0; i--) { GROW(i) cnt += c[i]; ra[i] = cnt ? AREA*cnt : 0; }
    for (int e = 0; e < 3; e++) { l[e] = 1e30f; h[e] = -1e30f; }
    cnt = 0;
    for (int i = 0; i < B-1; i++) {
      GROW(i) cnt += c[i];
      if (!cnt || cnt == n) continue;
      f cost = AREA*cnt+ra[i+1];
      if (cost < best) { best = cost; bd = d; bs = i; }
    }
  }
  int m;
  if (bd < 0) { if (n <= 8) return; m = a+n/2; }
  else {
    f s = B*.9999f/(ch[bd]-cl[bd]);
    int i = a, j = a+n-1;
    while (i <= j) { if ((int)((CC[3*TI[i]+bd]-cl[bd])*s) <= bs) i++; else { int t = TI[i]; TI[i] = TI[j]; TI[j--] = t; } }
    m = i;
    if (m == a || m == a+n) m = a+n/2;
  }
  int l = nn; nn += 2;
  q->a = l; q->n = 0;
  build(l, a, m-a); build(l+1, m, a+n-m);
}
void scene(int nt, const f *p) {
  free(N); free(T); free(TI);
  N = malloc(sizeof(Node)*(2*(size_t)nt+2)); T = malloc(sizeof(Tri)*nt); TI = malloc(sizeof(int)*nt);
  BB = malloc(sizeof(f)*6*nt); CC = malloc(sizeof(f)*3*nt);
  for (int i = 0; i < nt; i++) {
    TI[i] = i;
    for (int d = 0; d < 3; d++) {
      f a = p[9*i+d], b = p[9*i+3+d], c = p[9*i+6+d];
      BB[6*i+d] = fminf(a, fminf(b, c)); BB[6*i+3+d] = fmaxf(a, fmaxf(b, c)); CC[3*i+d] = (a+b+c)/3;
    }
  }
  nn = 1; build(0, 0, nt);
  for (int i = 0; i < nt; i++) {
    const f *q = p+9*TI[i];
    T[i].a = V(q[0], q[1], q[2]); T[i].e1 = V(q[3]-q[0], q[4]-q[1], q[5]-q[2]); T[i].e2 = V(q[6]-q[0], q[7]-q[1], q[8]-q[2]);
  }
  free(BB); free(CC);
}
static inline f slab(const Node *q, v3 o, v3 i, f tm) {
  f a = (q->lo[0]-o.x)*i.x, b = (q->hi[0]-o.x)*i.x, lo = fminf(a, b), hi = fmaxf(a, b);
  a = (q->lo[1]-o.y)*i.y; b = (q->hi[1]-o.y)*i.y; lo = fmaxf(lo, fminf(a, b)); hi = fminf(hi, fmaxf(a, b));
  a = (q->lo[2]-o.z)*i.z; b = (q->hi[2]-o.z)*i.z; lo = fmaxf(lo, fminf(a, b)); hi = fminf(hi, fmaxf(a, b));
  return hi*1.000002f >= fmaxf(lo, 0) && lo < tm ? lo : 1e30f;
}
// nearest hit, or any hit when any is set. Returns the triangle's place in TI, or -1
static int trace(v3 o, v3 d, f *tm, f *uu, f *vv, int any) {
  v3 i = V(1/(fabsf(d.x) < 1e-12f ? 1e-12f : d.x), 1/(fabsf(d.y) < 1e-12f ? 1e-12f : d.y), 1/(fabsf(d.z) < 1e-12f ? 1e-12f : d.z));
  int st[128], sp = 0, hit = -1, k = 0;
  if (slab(N, o, i, *tm) > 1e29f) return -1;
  for (;;) {
    Node *q = N+k;
    if (q->n) {
      for (int t = q->a; t < q->a+q->n; t++) {
        v3 pv = cross(d, T[t].e2); f det = dot(T[t].e1, pv);
        if (fabsf(det) < 1e-20f) continue;
        f id = 1/det; v3 s = sub(o, T[t].a); f u = dot(s, pv)*id;
        if (u < 0 || u > 1) continue;
        v3 qv = cross(s, T[t].e1); f v = dot(d, qv)*id;
        if (v < 0 || u+v > 1) continue;
        f h = dot(T[t].e2, qv)*id;
        if (h > 0 && h < *tm) { *tm = h; *uu = u; *vv = v; hit = t; if (any) return hit; }
      }
    } else {
      f a = slab(N+q->a, o, i, *tm), b = slab(N+q->a+1, o, i, *tm);
      int A = q->a, B = q->a+1;
      if (b < a) { f t = a; a = b; b = t; A = q->a+1; B = q->a; }
      if (b < 1e29f && sp < 127) st[sp++] = B;
      if (a < 1e29f) { k = A; continue; }
    }
    if (!sp) return hit;
    k = st[--sp];
  }
}
typedef struct { uint64_t s; } Rng;
static inline f rnd(Rng *r) {
  r->s = r->s*6364136223846793005ULL+1442695040888963407ULL;
  uint32_t x = (uint32_t)(((r->s >> 18) ^ r->s) >> 27), o = (uint32_t)(r->s >> 59);
  x = (x >> o) | (x << ((-o) & 31));
  return (x >> 8)*(1.f/16777216);
}
static inline void basis(v3 n, v3 *t, v3 *b) {
  f s = n.z >= 0 ? 1 : -1, a = -1/(s+n.z), c = n.x*n.y*a;
  *t = V(1+s*n.x*n.x*a, s*c, -s*n.x); *b = V(c, s+n.y*n.y*a, -n.y);
}
static inline v3 cosdir(v3 n, f u, f w) {
  v3 t, b; basis(n, &t, &b);
  f r = sqrtf(u), a = 6.2831853f*w;
  return add(add(mul(t, r*cosf(a)), mul(b, r*sinf(a))), mul(n, sqrtf(fmaxf(0, 1-u))));
}
// share of the hemisphere that is open within dist
void occlude(int n, const f *p, const f *nr, f dist, int rays, f *out) {
#pragma omp parallel for schedule(dynamic, 256)
  for (int i = 0; i < n; i++) {
    Rng r = {(uint64_t)i*2654435761u+17};
    v3 m = norm(V(nr[3*i], nr[3*i+1], nr[3*i+2])), o = add(V(p[3*i], p[3*i+1], p[3*i+2]), mul(m, 2e-5f));
    f j = rnd(&r), k = rnd(&r); int open = 0;
    for (int s = 0; s < rays; s++) {
      f t = dist, u, v, a = (s+j)/rays, b = k+s*.61803399f;
      if (trace(o, cosdir(m, a, b-floorf(b)), &t, &u, &v, 1) < 0) open++;
    }
    out[i] = (f)open/rays;
  }
}
// spread values known on a sparse lattice of texels to the rest of each chart
void spread(int px, int st, const int *ids, f *a) {
#pragma omp parallel for schedule(static, 16)
  for (int y = 0; y < px; y++) for (int x = 0; x < px; x++) {
    size_t k = (size_t)y*px+x;
    if (ids[k] < 0 || (x%st == 0 && y%st == 0)) continue;
    f s = 0, w = 0; int X = x/st*st, Y = y/st*st;
    for (int j = 0; j < 2; j++) for (int i = 0; i < 2; i++) {
      int q = X+i*st, r = Y+j*st;
      if (q >= px || r >= px || ids[(size_t)r*px+q] != ids[k]) continue;
      f g = (1-fabsf(x-q)/(f)st)*(1-fabsf(y-r)/(f)st)+1e-4f;
      s += g*a[(size_t)r*px+q]; w += g;
    }
    a[k] = w > 0 ? s/w : -1;
  }
}
