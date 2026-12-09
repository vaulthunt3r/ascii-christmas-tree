// LLVM may narrow calls on f32 operands. XP's system CRT exposes the double
// versions of these functions on x86.
extern double floor(double), ceil(double), sqrt(double), fmod(double, double);
float floorf(float x) { return (float)floor(x); }
float ceilf(float x) { return (float)ceil(x); }
float sqrtf(float x) { return (float)sqrt(x); }
float fmodf(float x, float y) { return (float)fmod(x, y); }
