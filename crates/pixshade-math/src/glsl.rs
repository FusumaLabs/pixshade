//! GLSL/AGSL-flavoured vectors for the translated shaders: [`Vec4`], [`Mat2`], the builtins of GLSL over
//! `f32`/[`Vec2`]/[`Vec3`]/[`Vec4`] (as the trait [`Gen`]) and the operators GLSL has and Rust does not.
//!
//! Plain Rust that rust-gpu accepts. The translator `agsl2rs` emits calls to these names; keep them when you edit.
#![allow(
    missing_docs,
    clippy::manual_clamp,
    reason = "every item is the GLSL builtin of the same name, and GLSL clamp never panics"
)]
use super::{Vec2, Vec3, vec2, vec3};
#[cfg(any(target_arch = "spirv", feature = "libm"))]
#[allow(
    unused_imports,
    reason = "on a std build with the feature `libm` the inherent float methods are used instead"
)]
use crate::prelude::*;
use std::ops::{Add, Div, Mul, Neg, Sub};

#[cfg_attr(not(target_arch = "spirv"), derive(Debug, PartialEq))]
#[derive(Clone, Copy, Default)]
/// A 4D vector of `f32`, like GLSL `vec4`: a colour with alpha, or a point.
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
/// A [`Vec4`].
pub const fn vec4(x: f32, y: f32, z: f32, w: f32) -> Vec4 {
    Vec4 { x, y, z, w }
}

#[cfg_attr(not(target_arch = "spirv"), derive(Debug, PartialEq))]
#[derive(Clone, Copy)]
/// A 2x2 matrix, column major like GLSL `mat2`.
pub struct Mat2 {
    pub c0: Vec2,
    pub c1: Vec2,
}
/// `mat2(a, b, c, d)`: the columns `(a, b)` and `(c, d)`.
pub const fn mat2(a: f32, b: f32, c: f32, d: f32) -> Mat2 {
    Mat2 {
        c0: vec2(a, b),
        c1: vec2(c, d),
    }
}
impl Mul<Vec2> for Mat2 {
    type Output = Vec2;
    fn mul(self, v: Vec2) -> Vec2 {
        vec2(
            self.c0.x * v.x + self.c1.x * v.y,
            self.c0.y * v.x + self.c1.y * v.y,
        )
    }
}
impl Mul<Mat2> for Vec2 {
    type Output = Vec2;
    fn mul(self, m: Mat2) -> Vec2 {
        vec2(
            self.x * m.c0.x + self.y * m.c0.y,
            self.x * m.c1.x + self.y * m.c1.y,
        )
    }
}
impl Mul for Mat2 {
    type Output = Mat2;
    fn mul(self, o: Mat2) -> Mat2 {
        Mat2 {
            c0: self * o.c0,
            c1: self * o.c1,
        }
    }
}

#[derive(Clone, Copy)]
#[cfg_attr(not(target_arch = "spirv"), derive(Debug, PartialEq))]
/// A 3x3 matrix, column major like GLSL `mat3`.
pub struct Mat3 {
    pub c0: Vec3,
    pub c1: Vec3,
    pub c2: Vec3,
}
/// `mat3(...)`: nine numbers, column by column.
#[allow(clippy::too_many_arguments, reason = "GLSL's constructor")]
pub const fn mat3(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32, g: f32, h: f32, i: f32) -> Mat3 {
    Mat3 {
        c0: vec3(a, b, c),
        c1: vec3(d, e, f),
        c2: vec3(g, h, i),
    }
}
impl Mul<Vec3> for Mat3 {
    type Output = Vec3;
    fn mul(self, v: Vec3) -> Vec3 {
        vec3(
            self.c0.x * v.x + self.c1.x * v.y + self.c2.x * v.z,
            self.c0.y * v.x + self.c1.y * v.y + self.c2.y * v.z,
            self.c0.z * v.x + self.c1.z * v.y + self.c2.z * v.z,
        )
    }
}
impl Mul<Mat3> for Vec3 {
    type Output = Vec3;
    fn mul(self, m: Mat3) -> Vec3 {
        vec3(
            self.x * m.c0.x + self.y * m.c0.y + self.z * m.c0.z,
            self.x * m.c1.x + self.y * m.c1.y + self.z * m.c1.z,
            self.x * m.c2.x + self.y * m.c2.y + self.z * m.c2.z,
        )
    }
}
impl Mul for Mat3 {
    type Output = Mat3;
    fn mul(self, o: Mat3) -> Mat3 {
        Mat3 {
            c0: self * o.c0,
            c1: self * o.c1,
            c2: self * o.c2,
        }
    }
}

macro_rules! vec4_ops {
    () => {
        impl Add for Vec4 {
            type Output = Vec4;
            fn add(self, o: Vec4) -> Vec4 {
                vec4(self.x + o.x, self.y + o.y, self.z + o.z, self.w + o.w)
            }
        }
        impl Sub for Vec4 {
            type Output = Vec4;
            fn sub(self, o: Vec4) -> Vec4 {
                vec4(self.x - o.x, self.y - o.y, self.z - o.z, self.w - o.w)
            }
        }
        impl Mul for Vec4 {
            type Output = Vec4;
            fn mul(self, o: Vec4) -> Vec4 {
                vec4(self.x * o.x, self.y * o.y, self.z * o.z, self.w * o.w)
            }
        }
        impl Div for Vec4 {
            type Output = Vec4;
            fn div(self, o: Vec4) -> Vec4 {
                vec4(self.x / o.x, self.y / o.y, self.z / o.z, self.w / o.w)
            }
        }
        impl Mul<f32> for Vec4 {
            type Output = Vec4;
            fn mul(self, o: f32) -> Vec4 {
                vec4(self.x * o, self.y * o, self.z * o, self.w * o)
            }
        }
        impl Div<f32> for Vec4 {
            type Output = Vec4;
            fn div(self, o: f32) -> Vec4 {
                vec4(self.x / o, self.y / o, self.z / o, self.w / o)
            }
        }
        impl Add<f32> for Vec4 {
            type Output = Vec4;
            fn add(self, o: f32) -> Vec4 {
                vec4(self.x + o, self.y + o, self.z + o, self.w + o)
            }
        }
        impl Sub<f32> for Vec4 {
            type Output = Vec4;
            fn sub(self, o: f32) -> Vec4 {
                vec4(self.x - o, self.y - o, self.z - o, self.w - o)
            }
        }
        impl Mul<Vec4> for f32 {
            type Output = Vec4;
            fn mul(self, o: Vec4) -> Vec4 {
                o * self
            }
        }
        impl Neg for Vec4 {
            type Output = Vec4;
            fn neg(self) -> Vec4 {
                vec4(-self.x, -self.y, -self.z, -self.w)
            }
        }
    };
}
vec4_ops!();

/// The scalar-on-the-left operators Rust does not derive: `1.0 - v`, `1.0 / v`, `1.0 + v`.
macro_rules! scalar_left {
    ($t:ident { $($f:ident),+ }) => {
        impl Add<$t> for f32 { type Output = $t; fn add(self, o: $t) -> $t { $t { $($f: self + o.$f),+ } } }
        impl Sub<$t> for f32 { type Output = $t; fn sub(self, o: $t) -> $t { $t { $($f: self - o.$f),+ } } }
        impl Div<$t> for f32 { type Output = $t; fn div(self, o: $t) -> $t { $t { $($f: self / o.$f),+ } } }
    };
}
scalar_left!(Vec2 { x, y });
scalar_left!(Vec3 { x, y, z });
scalar_left!(Vec4 { x, y, z, w });
/// A GLSL `genType`: `f32` or a vector; every builtin is applied to each component.
pub trait Gen: Copy {
    fn splat(s: f32) -> Self;
    fn g_sin(self) -> Self;
    fn g_cos(self) -> Self;
    fn g_tan(self) -> Self;
    fn g_asin(self) -> Self;
    fn g_acos(self) -> Self;
    fn g_atan(self) -> Self;
    fn g_exp(self) -> Self;
    fn g_exp2(self) -> Self;
    fn g_ln(self) -> Self;
    fn g_log2(self) -> Self;
    fn g_sqrt(self) -> Self;
    fn g_abs(self) -> Self;
    fn g_floor(self) -> Self;
    fn g_ceil(self) -> Self;
    fn g_fract(self) -> Self;
    fn g_sign(self) -> Self;
    fn g_inversesqrt(self) -> Self;
    fn g_radians(self) -> Self;
    fn g_degrees(self) -> Self;
    fn g_round(self) -> Self;
    fn g_trunc(self) -> Self;
    fn g_min(self, o: Self) -> Self;
    fn g_max(self, o: Self) -> Self;
    fn g_pow(self, o: Self) -> Self;
    fn g_modulo(self, o: Self) -> Self;
    fn g_atan2(self, o: Self) -> Self;
    fn g_step(self, o: Self) -> Self;
    fn g_mix(self, b: Self, c: Self) -> Self;
    fn g_clamp(self, b: Self, c: Self) -> Self;
    fn g_smoothstep(self, b: Self, c: Self) -> Self;
}
impl Gen for f32 {
    fn splat(s: f32) -> f32 {
        s
    }
    fn g_sin(self) -> f32 {
        self.sin()
    }
    fn g_cos(self) -> f32 {
        self.cos()
    }
    fn g_tan(self) -> f32 {
        self.tan()
    }
    fn g_asin(self) -> f32 {
        self.asin()
    }
    fn g_acos(self) -> f32 {
        self.acos()
    }
    fn g_atan(self) -> f32 {
        self.atan()
    }
    fn g_exp(self) -> f32 {
        self.exp()
    }
    fn g_exp2(self) -> f32 {
        self.exp2()
    }
    fn g_ln(self) -> f32 {
        self.ln()
    }
    fn g_log2(self) -> f32 {
        self.log2()
    }
    fn g_sqrt(self) -> f32 {
        self.sqrt()
    }
    fn g_abs(self) -> f32 {
        self.abs()
    }
    fn g_floor(self) -> f32 {
        self.floor()
    }
    fn g_ceil(self) -> f32 {
        self.ceil()
    }
    fn g_fract(self) -> f32 {
        let x = self;
        x - x.floor()
    }
    fn g_sign(self) -> f32 {
        let x = self;
        if x > 0.0 {
            1.0
        } else if x < 0.0 {
            -1.0
        } else {
            0.0
        }
    }
    fn g_inversesqrt(self) -> f32 {
        let x = self;
        1.0 / x.sqrt()
    }
    fn g_radians(self) -> f32 {
        let x = self;
        x * 0.017_453_292
    }
    fn g_degrees(self) -> f32 {
        let x = self;
        x * 57.295_78
    }
    fn g_round(self) -> f32 {
        let x = self;
        (x + 0.5).floor()
    }
    fn g_trunc(self) -> f32 {
        let x = self;
        if x < 0.0 { x.ceil() } else { x.floor() }
    }
    fn g_min(self, o: f32) -> f32 {
        let (a, b) = (self, o);
        if a < b { a } else { b }
    }
    fn g_max(self, o: f32) -> f32 {
        let (a, b) = (self, o);
        if a > b { a } else { b }
    }
    fn g_pow(self, o: f32) -> f32 {
        let (a, b) = (self, o);
        a.powf(b)
    }
    fn g_modulo(self, o: f32) -> f32 {
        let (a, b) = (self, o);
        a - b * (a / b).floor()
    }
    fn g_atan2(self, o: f32) -> f32 {
        let (a, b) = (self, o);
        a.atan2(b)
    }
    fn g_step(self, o: f32) -> f32 {
        let (a, b) = (self, o);
        if b < a { 0.0 } else { 1.0 }
    }
    fn g_mix(self, b: f32, c: f32) -> f32 {
        let a = self;
        a + (b - a) * c
    }
    fn g_clamp(self, b: f32, c: f32) -> f32 {
        let a = self;
        {
            let lo = if a > b { a } else { b };
            if lo < c { lo } else { c }
        }
    }
    fn g_smoothstep(self, b: f32, c: f32) -> f32 {
        let a = self;
        {
            let q = (c - a) / (b - a);
            let t = if q < 0.0 {
                0.0
            } else if q > 1.0 {
                1.0
            } else {
                q
            };
            t * t * (3.0 - 2.0 * t)
        }
    }
}
impl Gen for Vec2 {
    fn splat(s: f32) -> Vec2 {
        Vec2 { x: s, y: s }
    }
    fn g_sin(self) -> Vec2 {
        Vec2 {
            x: self.x.sin(),
            y: self.y.sin(),
        }
    }
    fn g_cos(self) -> Vec2 {
        Vec2 {
            x: self.x.cos(),
            y: self.y.cos(),
        }
    }
    fn g_tan(self) -> Vec2 {
        Vec2 {
            x: self.x.tan(),
            y: self.y.tan(),
        }
    }
    fn g_asin(self) -> Vec2 {
        Vec2 {
            x: self.x.asin(),
            y: self.y.asin(),
        }
    }
    fn g_acos(self) -> Vec2 {
        Vec2 {
            x: self.x.acos(),
            y: self.y.acos(),
        }
    }
    fn g_atan(self) -> Vec2 {
        Vec2 {
            x: self.x.atan(),
            y: self.y.atan(),
        }
    }
    fn g_exp(self) -> Vec2 {
        Vec2 {
            x: self.x.exp(),
            y: self.y.exp(),
        }
    }
    fn g_exp2(self) -> Vec2 {
        Vec2 {
            x: self.x.exp2(),
            y: self.y.exp2(),
        }
    }
    fn g_ln(self) -> Vec2 {
        Vec2 {
            x: self.x.ln(),
            y: self.y.ln(),
        }
    }
    fn g_log2(self) -> Vec2 {
        Vec2 {
            x: self.x.log2(),
            y: self.y.log2(),
        }
    }
    fn g_sqrt(self) -> Vec2 {
        Vec2 {
            x: self.x.sqrt(),
            y: self.y.sqrt(),
        }
    }
    fn g_abs(self) -> Vec2 {
        Vec2 {
            x: self.x.abs(),
            y: self.y.abs(),
        }
    }
    fn g_floor(self) -> Vec2 {
        Vec2 {
            x: self.x.floor(),
            y: self.y.floor(),
        }
    }
    fn g_ceil(self) -> Vec2 {
        Vec2 {
            x: self.x.ceil(),
            y: self.y.ceil(),
        }
    }
    fn g_fract(self) -> Vec2 {
        Vec2 {
            x: {
                let x = self.x;
                x - x.floor()
            },
            y: {
                let x = self.y;
                x - x.floor()
            },
        }
    }
    fn g_sign(self) -> Vec2 {
        Vec2 {
            x: {
                let x = self.x;
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            },
            y: {
                let x = self.y;
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            },
        }
    }
    fn g_inversesqrt(self) -> Vec2 {
        Vec2 {
            x: {
                let x = self.x;
                1.0 / x.sqrt()
            },
            y: {
                let x = self.y;
                1.0 / x.sqrt()
            },
        }
    }
    fn g_radians(self) -> Vec2 {
        Vec2 {
            x: {
                let x = self.x;
                x * 0.017_453_292
            },
            y: {
                let x = self.y;
                x * 0.017_453_292
            },
        }
    }
    fn g_degrees(self) -> Vec2 {
        Vec2 {
            x: {
                let x = self.x;
                x * 57.295_78
            },
            y: {
                let x = self.y;
                x * 57.295_78
            },
        }
    }
    fn g_round(self) -> Vec2 {
        Vec2 {
            x: {
                let x = self.x;
                (x + 0.5).floor()
            },
            y: {
                let x = self.y;
                (x + 0.5).floor()
            },
        }
    }
    fn g_trunc(self) -> Vec2 {
        Vec2 {
            x: {
                let x = self.x;
                if x < 0.0 { x.ceil() } else { x.floor() }
            },
            y: {
                let x = self.y;
                if x < 0.0 { x.ceil() } else { x.floor() }
            },
        }
    }
    fn g_min(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: {
                let (a, b) = (self.x, o.x);
                if a < b { a } else { b }
            },
            y: {
                let (a, b) = (self.y, o.y);
                if a < b { a } else { b }
            },
        }
    }
    fn g_max(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: {
                let (a, b) = (self.x, o.x);
                if a > b { a } else { b }
            },
            y: {
                let (a, b) = (self.y, o.y);
                if a > b { a } else { b }
            },
        }
    }
    fn g_pow(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: {
                let (a, b) = (self.x, o.x);
                a.powf(b)
            },
            y: {
                let (a, b) = (self.y, o.y);
                a.powf(b)
            },
        }
    }
    fn g_modulo(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: {
                let (a, b) = (self.x, o.x);
                a - b * (a / b).floor()
            },
            y: {
                let (a, b) = (self.y, o.y);
                a - b * (a / b).floor()
            },
        }
    }
    fn g_atan2(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: {
                let (a, b) = (self.x, o.x);
                a.atan2(b)
            },
            y: {
                let (a, b) = (self.y, o.y);
                a.atan2(b)
            },
        }
    }
    fn g_step(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: {
                let (a, b) = (self.x, o.x);
                if b < a { 0.0 } else { 1.0 }
            },
            y: {
                let (a, b) = (self.y, o.y);
                if b < a { 0.0 } else { 1.0 }
            },
        }
    }
    fn g_mix(self, b: Vec2, c: Vec2) -> Vec2 {
        Vec2 {
            x: {
                let (a, b, c) = (self.x, b.x, c.x);
                a + (b - a) * c
            },
            y: {
                let (a, b, c) = (self.y, b.y, c.y);
                a + (b - a) * c
            },
        }
    }
    fn g_clamp(self, b: Vec2, c: Vec2) -> Vec2 {
        Vec2 {
            x: {
                let (a, b, c) = (self.x, b.x, c.x);
                {
                    let lo = if a > b { a } else { b };
                    if lo < c { lo } else { c }
                }
            },
            y: {
                let (a, b, c) = (self.y, b.y, c.y);
                {
                    let lo = if a > b { a } else { b };
                    if lo < c { lo } else { c }
                }
            },
        }
    }
    fn g_smoothstep(self, b: Vec2, c: Vec2) -> Vec2 {
        Vec2 {
            x: {
                let (a, b, c) = (self.x, b.x, c.x);
                {
                    let q = (c - a) / (b - a);
                    let t = if q < 0.0 {
                        0.0
                    } else if q > 1.0 {
                        1.0
                    } else {
                        q
                    };
                    t * t * (3.0 - 2.0 * t)
                }
            },
            y: {
                let (a, b, c) = (self.y, b.y, c.y);
                {
                    let q = (c - a) / (b - a);
                    let t = if q < 0.0 {
                        0.0
                    } else if q > 1.0 {
                        1.0
                    } else {
                        q
                    };
                    t * t * (3.0 - 2.0 * t)
                }
            },
        }
    }
}
impl Gen for Vec3 {
    fn splat(s: f32) -> Vec3 {
        Vec3 { x: s, y: s, z: s }
    }
    fn g_sin(self) -> Vec3 {
        Vec3 {
            x: self.x.sin(),
            y: self.y.sin(),
            z: self.z.sin(),
        }
    }
    fn g_cos(self) -> Vec3 {
        Vec3 {
            x: self.x.cos(),
            y: self.y.cos(),
            z: self.z.cos(),
        }
    }
    fn g_tan(self) -> Vec3 {
        Vec3 {
            x: self.x.tan(),
            y: self.y.tan(),
            z: self.z.tan(),
        }
    }
    fn g_asin(self) -> Vec3 {
        Vec3 {
            x: self.x.asin(),
            y: self.y.asin(),
            z: self.z.asin(),
        }
    }
    fn g_acos(self) -> Vec3 {
        Vec3 {
            x: self.x.acos(),
            y: self.y.acos(),
            z: self.z.acos(),
        }
    }
    fn g_atan(self) -> Vec3 {
        Vec3 {
            x: self.x.atan(),
            y: self.y.atan(),
            z: self.z.atan(),
        }
    }
    fn g_exp(self) -> Vec3 {
        Vec3 {
            x: self.x.exp(),
            y: self.y.exp(),
            z: self.z.exp(),
        }
    }
    fn g_exp2(self) -> Vec3 {
        Vec3 {
            x: self.x.exp2(),
            y: self.y.exp2(),
            z: self.z.exp2(),
        }
    }
    fn g_ln(self) -> Vec3 {
        Vec3 {
            x: self.x.ln(),
            y: self.y.ln(),
            z: self.z.ln(),
        }
    }
    fn g_log2(self) -> Vec3 {
        Vec3 {
            x: self.x.log2(),
            y: self.y.log2(),
            z: self.z.log2(),
        }
    }
    fn g_sqrt(self) -> Vec3 {
        Vec3 {
            x: self.x.sqrt(),
            y: self.y.sqrt(),
            z: self.z.sqrt(),
        }
    }
    fn g_abs(self) -> Vec3 {
        Vec3 {
            x: self.x.abs(),
            y: self.y.abs(),
            z: self.z.abs(),
        }
    }
    fn g_floor(self) -> Vec3 {
        Vec3 {
            x: self.x.floor(),
            y: self.y.floor(),
            z: self.z.floor(),
        }
    }
    fn g_ceil(self) -> Vec3 {
        Vec3 {
            x: self.x.ceil(),
            y: self.y.ceil(),
            z: self.z.ceil(),
        }
    }
    fn g_fract(self) -> Vec3 {
        Vec3 {
            x: {
                let x = self.x;
                x - x.floor()
            },
            y: {
                let x = self.y;
                x - x.floor()
            },
            z: {
                let x = self.z;
                x - x.floor()
            },
        }
    }
    fn g_sign(self) -> Vec3 {
        Vec3 {
            x: {
                let x = self.x;
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            },
            y: {
                let x = self.y;
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            },
            z: {
                let x = self.z;
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            },
        }
    }
    fn g_inversesqrt(self) -> Vec3 {
        Vec3 {
            x: {
                let x = self.x;
                1.0 / x.sqrt()
            },
            y: {
                let x = self.y;
                1.0 / x.sqrt()
            },
            z: {
                let x = self.z;
                1.0 / x.sqrt()
            },
        }
    }
    fn g_radians(self) -> Vec3 {
        Vec3 {
            x: {
                let x = self.x;
                x * 0.017_453_292
            },
            y: {
                let x = self.y;
                x * 0.017_453_292
            },
            z: {
                let x = self.z;
                x * 0.017_453_292
            },
        }
    }
    fn g_degrees(self) -> Vec3 {
        Vec3 {
            x: {
                let x = self.x;
                x * 57.295_78
            },
            y: {
                let x = self.y;
                x * 57.295_78
            },
            z: {
                let x = self.z;
                x * 57.295_78
            },
        }
    }
    fn g_round(self) -> Vec3 {
        Vec3 {
            x: {
                let x = self.x;
                (x + 0.5).floor()
            },
            y: {
                let x = self.y;
                (x + 0.5).floor()
            },
            z: {
                let x = self.z;
                (x + 0.5).floor()
            },
        }
    }
    fn g_trunc(self) -> Vec3 {
        Vec3 {
            x: {
                let x = self.x;
                if x < 0.0 { x.ceil() } else { x.floor() }
            },
            y: {
                let x = self.y;
                if x < 0.0 { x.ceil() } else { x.floor() }
            },
            z: {
                let x = self.z;
                if x < 0.0 { x.ceil() } else { x.floor() }
            },
        }
    }
    fn g_min(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: {
                let (a, b) = (self.x, o.x);
                if a < b { a } else { b }
            },
            y: {
                let (a, b) = (self.y, o.y);
                if a < b { a } else { b }
            },
            z: {
                let (a, b) = (self.z, o.z);
                if a < b { a } else { b }
            },
        }
    }
    fn g_max(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: {
                let (a, b) = (self.x, o.x);
                if a > b { a } else { b }
            },
            y: {
                let (a, b) = (self.y, o.y);
                if a > b { a } else { b }
            },
            z: {
                let (a, b) = (self.z, o.z);
                if a > b { a } else { b }
            },
        }
    }
    fn g_pow(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: {
                let (a, b) = (self.x, o.x);
                a.powf(b)
            },
            y: {
                let (a, b) = (self.y, o.y);
                a.powf(b)
            },
            z: {
                let (a, b) = (self.z, o.z);
                a.powf(b)
            },
        }
    }
    fn g_modulo(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: {
                let (a, b) = (self.x, o.x);
                a - b * (a / b).floor()
            },
            y: {
                let (a, b) = (self.y, o.y);
                a - b * (a / b).floor()
            },
            z: {
                let (a, b) = (self.z, o.z);
                a - b * (a / b).floor()
            },
        }
    }
    fn g_atan2(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: {
                let (a, b) = (self.x, o.x);
                a.atan2(b)
            },
            y: {
                let (a, b) = (self.y, o.y);
                a.atan2(b)
            },
            z: {
                let (a, b) = (self.z, o.z);
                a.atan2(b)
            },
        }
    }
    fn g_step(self, o: Vec3) -> Vec3 {
        Vec3 {
            x: {
                let (a, b) = (self.x, o.x);
                if b < a { 0.0 } else { 1.0 }
            },
            y: {
                let (a, b) = (self.y, o.y);
                if b < a { 0.0 } else { 1.0 }
            },
            z: {
                let (a, b) = (self.z, o.z);
                if b < a { 0.0 } else { 1.0 }
            },
        }
    }
    fn g_mix(self, b: Vec3, c: Vec3) -> Vec3 {
        Vec3 {
            x: {
                let (a, b, c) = (self.x, b.x, c.x);
                a + (b - a) * c
            },
            y: {
                let (a, b, c) = (self.y, b.y, c.y);
                a + (b - a) * c
            },
            z: {
                let (a, b, c) = (self.z, b.z, c.z);
                a + (b - a) * c
            },
        }
    }
    fn g_clamp(self, b: Vec3, c: Vec3) -> Vec3 {
        Vec3 {
            x: {
                let (a, b, c) = (self.x, b.x, c.x);
                {
                    let lo = if a > b { a } else { b };
                    if lo < c { lo } else { c }
                }
            },
            y: {
                let (a, b, c) = (self.y, b.y, c.y);
                {
                    let lo = if a > b { a } else { b };
                    if lo < c { lo } else { c }
                }
            },
            z: {
                let (a, b, c) = (self.z, b.z, c.z);
                {
                    let lo = if a > b { a } else { b };
                    if lo < c { lo } else { c }
                }
            },
        }
    }
    fn g_smoothstep(self, b: Vec3, c: Vec3) -> Vec3 {
        Vec3 {
            x: {
                let (a, b, c) = (self.x, b.x, c.x);
                {
                    let q = (c - a) / (b - a);
                    let t = if q < 0.0 {
                        0.0
                    } else if q > 1.0 {
                        1.0
                    } else {
                        q
                    };
                    t * t * (3.0 - 2.0 * t)
                }
            },
            y: {
                let (a, b, c) = (self.y, b.y, c.y);
                {
                    let q = (c - a) / (b - a);
                    let t = if q < 0.0 {
                        0.0
                    } else if q > 1.0 {
                        1.0
                    } else {
                        q
                    };
                    t * t * (3.0 - 2.0 * t)
                }
            },
            z: {
                let (a, b, c) = (self.z, b.z, c.z);
                {
                    let q = (c - a) / (b - a);
                    let t = if q < 0.0 {
                        0.0
                    } else if q > 1.0 {
                        1.0
                    } else {
                        q
                    };
                    t * t * (3.0 - 2.0 * t)
                }
            },
        }
    }
}
impl Gen for Vec4 {
    fn splat(s: f32) -> Vec4 {
        Vec4 {
            x: s,
            y: s,
            z: s,
            w: s,
        }
    }
    fn g_sin(self) -> Vec4 {
        Vec4 {
            x: self.x.sin(),
            y: self.y.sin(),
            z: self.z.sin(),
            w: self.w.sin(),
        }
    }
    fn g_cos(self) -> Vec4 {
        Vec4 {
            x: self.x.cos(),
            y: self.y.cos(),
            z: self.z.cos(),
            w: self.w.cos(),
        }
    }
    fn g_tan(self) -> Vec4 {
        Vec4 {
            x: self.x.tan(),
            y: self.y.tan(),
            z: self.z.tan(),
            w: self.w.tan(),
        }
    }
    fn g_asin(self) -> Vec4 {
        Vec4 {
            x: self.x.asin(),
            y: self.y.asin(),
            z: self.z.asin(),
            w: self.w.asin(),
        }
    }
    fn g_acos(self) -> Vec4 {
        Vec4 {
            x: self.x.acos(),
            y: self.y.acos(),
            z: self.z.acos(),
            w: self.w.acos(),
        }
    }
    fn g_atan(self) -> Vec4 {
        Vec4 {
            x: self.x.atan(),
            y: self.y.atan(),
            z: self.z.atan(),
            w: self.w.atan(),
        }
    }
    fn g_exp(self) -> Vec4 {
        Vec4 {
            x: self.x.exp(),
            y: self.y.exp(),
            z: self.z.exp(),
            w: self.w.exp(),
        }
    }
    fn g_exp2(self) -> Vec4 {
        Vec4 {
            x: self.x.exp2(),
            y: self.y.exp2(),
            z: self.z.exp2(),
            w: self.w.exp2(),
        }
    }
    fn g_ln(self) -> Vec4 {
        Vec4 {
            x: self.x.ln(),
            y: self.y.ln(),
            z: self.z.ln(),
            w: self.w.ln(),
        }
    }
    fn g_log2(self) -> Vec4 {
        Vec4 {
            x: self.x.log2(),
            y: self.y.log2(),
            z: self.z.log2(),
            w: self.w.log2(),
        }
    }
    fn g_sqrt(self) -> Vec4 {
        Vec4 {
            x: self.x.sqrt(),
            y: self.y.sqrt(),
            z: self.z.sqrt(),
            w: self.w.sqrt(),
        }
    }
    fn g_abs(self) -> Vec4 {
        Vec4 {
            x: self.x.abs(),
            y: self.y.abs(),
            z: self.z.abs(),
            w: self.w.abs(),
        }
    }
    fn g_floor(self) -> Vec4 {
        Vec4 {
            x: self.x.floor(),
            y: self.y.floor(),
            z: self.z.floor(),
            w: self.w.floor(),
        }
    }
    fn g_ceil(self) -> Vec4 {
        Vec4 {
            x: self.x.ceil(),
            y: self.y.ceil(),
            z: self.z.ceil(),
            w: self.w.ceil(),
        }
    }
    fn g_fract(self) -> Vec4 {
        Vec4 {
            x: {
                let x = self.x;
                x - x.floor()
            },
            y: {
                let x = self.y;
                x - x.floor()
            },
            z: {
                let x = self.z;
                x - x.floor()
            },
            w: {
                let x = self.w;
                x - x.floor()
            },
        }
    }
    fn g_sign(self) -> Vec4 {
        Vec4 {
            x: {
                let x = self.x;
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            },
            y: {
                let x = self.y;
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            },
            z: {
                let x = self.z;
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            },
            w: {
                let x = self.w;
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            },
        }
    }
    fn g_inversesqrt(self) -> Vec4 {
        Vec4 {
            x: {
                let x = self.x;
                1.0 / x.sqrt()
            },
            y: {
                let x = self.y;
                1.0 / x.sqrt()
            },
            z: {
                let x = self.z;
                1.0 / x.sqrt()
            },
            w: {
                let x = self.w;
                1.0 / x.sqrt()
            },
        }
    }
    fn g_radians(self) -> Vec4 {
        Vec4 {
            x: {
                let x = self.x;
                x * 0.017_453_292
            },
            y: {
                let x = self.y;
                x * 0.017_453_292
            },
            z: {
                let x = self.z;
                x * 0.017_453_292
            },
            w: {
                let x = self.w;
                x * 0.017_453_292
            },
        }
    }
    fn g_degrees(self) -> Vec4 {
        Vec4 {
            x: {
                let x = self.x;
                x * 57.295_78
            },
            y: {
                let x = self.y;
                x * 57.295_78
            },
            z: {
                let x = self.z;
                x * 57.295_78
            },
            w: {
                let x = self.w;
                x * 57.295_78
            },
        }
    }
    fn g_round(self) -> Vec4 {
        Vec4 {
            x: {
                let x = self.x;
                (x + 0.5).floor()
            },
            y: {
                let x = self.y;
                (x + 0.5).floor()
            },
            z: {
                let x = self.z;
                (x + 0.5).floor()
            },
            w: {
                let x = self.w;
                (x + 0.5).floor()
            },
        }
    }
    fn g_trunc(self) -> Vec4 {
        Vec4 {
            x: {
                let x = self.x;
                if x < 0.0 { x.ceil() } else { x.floor() }
            },
            y: {
                let x = self.y;
                if x < 0.0 { x.ceil() } else { x.floor() }
            },
            z: {
                let x = self.z;
                if x < 0.0 { x.ceil() } else { x.floor() }
            },
            w: {
                let x = self.w;
                if x < 0.0 { x.ceil() } else { x.floor() }
            },
        }
    }
    fn g_min(self, o: Vec4) -> Vec4 {
        Vec4 {
            x: {
                let (a, b) = (self.x, o.x);
                if a < b { a } else { b }
            },
            y: {
                let (a, b) = (self.y, o.y);
                if a < b { a } else { b }
            },
            z: {
                let (a, b) = (self.z, o.z);
                if a < b { a } else { b }
            },
            w: {
                let (a, b) = (self.w, o.w);
                if a < b { a } else { b }
            },
        }
    }
    fn g_max(self, o: Vec4) -> Vec4 {
        Vec4 {
            x: {
                let (a, b) = (self.x, o.x);
                if a > b { a } else { b }
            },
            y: {
                let (a, b) = (self.y, o.y);
                if a > b { a } else { b }
            },
            z: {
                let (a, b) = (self.z, o.z);
                if a > b { a } else { b }
            },
            w: {
                let (a, b) = (self.w, o.w);
                if a > b { a } else { b }
            },
        }
    }
    fn g_pow(self, o: Vec4) -> Vec4 {
        Vec4 {
            x: {
                let (a, b) = (self.x, o.x);
                a.powf(b)
            },
            y: {
                let (a, b) = (self.y, o.y);
                a.powf(b)
            },
            z: {
                let (a, b) = (self.z, o.z);
                a.powf(b)
            },
            w: {
                let (a, b) = (self.w, o.w);
                a.powf(b)
            },
        }
    }
    fn g_modulo(self, o: Vec4) -> Vec4 {
        Vec4 {
            x: {
                let (a, b) = (self.x, o.x);
                a - b * (a / b).floor()
            },
            y: {
                let (a, b) = (self.y, o.y);
                a - b * (a / b).floor()
            },
            z: {
                let (a, b) = (self.z, o.z);
                a - b * (a / b).floor()
            },
            w: {
                let (a, b) = (self.w, o.w);
                a - b * (a / b).floor()
            },
        }
    }
    fn g_atan2(self, o: Vec4) -> Vec4 {
        Vec4 {
            x: {
                let (a, b) = (self.x, o.x);
                a.atan2(b)
            },
            y: {
                let (a, b) = (self.y, o.y);
                a.atan2(b)
            },
            z: {
                let (a, b) = (self.z, o.z);
                a.atan2(b)
            },
            w: {
                let (a, b) = (self.w, o.w);
                a.atan2(b)
            },
        }
    }
    fn g_step(self, o: Vec4) -> Vec4 {
        Vec4 {
            x: {
                let (a, b) = (self.x, o.x);
                if b < a { 0.0 } else { 1.0 }
            },
            y: {
                let (a, b) = (self.y, o.y);
                if b < a { 0.0 } else { 1.0 }
            },
            z: {
                let (a, b) = (self.z, o.z);
                if b < a { 0.0 } else { 1.0 }
            },
            w: {
                let (a, b) = (self.w, o.w);
                if b < a { 0.0 } else { 1.0 }
            },
        }
    }
    fn g_mix(self, b: Vec4, c: Vec4) -> Vec4 {
        Vec4 {
            x: {
                let (a, b, c) = (self.x, b.x, c.x);
                a + (b - a) * c
            },
            y: {
                let (a, b, c) = (self.y, b.y, c.y);
                a + (b - a) * c
            },
            z: {
                let (a, b, c) = (self.z, b.z, c.z);
                a + (b - a) * c
            },
            w: {
                let (a, b, c) = (self.w, b.w, c.w);
                a + (b - a) * c
            },
        }
    }
    fn g_clamp(self, b: Vec4, c: Vec4) -> Vec4 {
        Vec4 {
            x: {
                let (a, b, c) = (self.x, b.x, c.x);
                {
                    let lo = if a > b { a } else { b };
                    if lo < c { lo } else { c }
                }
            },
            y: {
                let (a, b, c) = (self.y, b.y, c.y);
                {
                    let lo = if a > b { a } else { b };
                    if lo < c { lo } else { c }
                }
            },
            z: {
                let (a, b, c) = (self.z, b.z, c.z);
                {
                    let lo = if a > b { a } else { b };
                    if lo < c { lo } else { c }
                }
            },
            w: {
                let (a, b, c) = (self.w, b.w, c.w);
                {
                    let lo = if a > b { a } else { b };
                    if lo < c { lo } else { c }
                }
            },
        }
    }
    fn g_smoothstep(self, b: Vec4, c: Vec4) -> Vec4 {
        Vec4 {
            x: {
                let (a, b, c) = (self.x, b.x, c.x);
                {
                    let q = (c - a) / (b - a);
                    let t = if q < 0.0 {
                        0.0
                    } else if q > 1.0 {
                        1.0
                    } else {
                        q
                    };
                    t * t * (3.0 - 2.0 * t)
                }
            },
            y: {
                let (a, b, c) = (self.y, b.y, c.y);
                {
                    let q = (c - a) / (b - a);
                    let t = if q < 0.0 {
                        0.0
                    } else if q > 1.0 {
                        1.0
                    } else {
                        q
                    };
                    t * t * (3.0 - 2.0 * t)
                }
            },
            z: {
                let (a, b, c) = (self.z, b.z, c.z);
                {
                    let q = (c - a) / (b - a);
                    let t = if q < 0.0 {
                        0.0
                    } else if q > 1.0 {
                        1.0
                    } else {
                        q
                    };
                    t * t * (3.0 - 2.0 * t)
                }
            },
            w: {
                let (a, b, c) = (self.w, b.w, c.w);
                {
                    let q = (c - a) / (b - a);
                    let t = if q < 0.0 {
                        0.0
                    } else if q > 1.0 {
                        1.0
                    } else {
                        q
                    };
                    t * t * (3.0 - 2.0 * t)
                }
            },
        }
    }
}

pub fn sin<T: Gen>(x: T) -> T {
    x.g_sin()
}
pub fn cos<T: Gen>(x: T) -> T {
    x.g_cos()
}
pub fn tan<T: Gen>(x: T) -> T {
    x.g_tan()
}
pub fn asin<T: Gen>(x: T) -> T {
    x.g_asin()
}
pub fn acos<T: Gen>(x: T) -> T {
    x.g_acos()
}
pub fn atan<T: Gen>(x: T) -> T {
    x.g_atan()
}
pub fn exp<T: Gen>(x: T) -> T {
    x.g_exp()
}
pub fn exp2<T: Gen>(x: T) -> T {
    x.g_exp2()
}
pub fn log<T: Gen>(x: T) -> T {
    x.g_ln()
}
pub fn log2<T: Gen>(x: T) -> T {
    x.g_log2()
}
pub fn sqrt<T: Gen>(x: T) -> T {
    x.g_sqrt()
}
pub fn abs<T: Gen>(x: T) -> T {
    x.g_abs()
}
pub fn floor<T: Gen>(x: T) -> T {
    x.g_floor()
}
pub fn ceil<T: Gen>(x: T) -> T {
    x.g_ceil()
}
pub fn fract<T: Gen>(x: T) -> T {
    x.g_fract()
}
pub fn sign<T: Gen>(x: T) -> T {
    x.g_sign()
}
pub fn inversesqrt<T: Gen>(x: T) -> T {
    x.g_inversesqrt()
}
pub fn radians<T: Gen>(x: T) -> T {
    x.g_radians()
}
pub fn degrees<T: Gen>(x: T) -> T {
    x.g_degrees()
}
pub fn round<T: Gen>(x: T) -> T {
    x.g_round()
}
pub fn trunc<T: Gen>(x: T) -> T {
    x.g_trunc()
}
pub fn min<T: Gen>(a: T, b: T) -> T {
    a.g_min(b)
}
pub fn max<T: Gen>(a: T, b: T) -> T {
    a.g_max(b)
}
pub fn pow<T: Gen>(a: T, b: T) -> T {
    a.g_pow(b)
}
pub fn modulo<T: Gen>(a: T, b: T) -> T {
    a.g_modulo(b)
}
pub fn atan2<T: Gen>(a: T, b: T) -> T {
    a.g_atan2(b)
}
pub fn step<T: Gen>(a: T, b: T) -> T {
    a.g_step(b)
}
pub fn mix<T: Gen>(a: T, b: T, c: T) -> T {
    a.g_mix(b, c)
}
pub fn clamp<T: Gen>(a: T, b: T, c: T) -> T {
    a.g_clamp(b, c)
}
pub fn smoothstep<T: Gen>(a: T, b: T, c: T) -> T {
    a.g_smoothstep(b, c)
}

/// The vector builtins: `length`, `dot`, `distance`, `normalize`.
pub trait Vn: Gen {
    fn dot_(self, o: Self) -> f32;
}
impl Vn for f32 {
    fn dot_(self, o: f32) -> f32 {
        self * o
    }
}
impl Vn for Vec2 {
    fn dot_(self, o: Vec2) -> f32 {
        self.x * o.x + self.y * o.y
    }
}
impl Vn for Vec3 {
    fn dot_(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
}
impl Vn for Vec4 {
    fn dot_(self, o: Vec4) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
    }
}
pub fn dot<T: Vn>(a: T, b: T) -> f32 {
    a.dot_(b)
}
pub fn length<T: Vn>(a: T) -> f32 {
    a.dot_(a).sqrt()
}
pub fn distance<T: Vn + Sub<Output = T>>(a: T, b: T) -> f32 {
    length(a - b)
}
pub fn normalize<T: Vn + Mul<f32, Output = T>>(a: T) -> T {
    a * (1.0 / a.dot_(a).sqrt())
}
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    vec3(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
pub fn reflect<T: Vn + Mul<f32, Output = T> + Sub<Output = T>>(i: T, n: T) -> T {
    i - n * (2.0 * n.dot_(i))
}
