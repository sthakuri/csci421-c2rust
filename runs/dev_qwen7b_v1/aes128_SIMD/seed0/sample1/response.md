### FILE: src/aes.rs

```rust
pub const NB: usize = 4;
pub const NR: usize = 10;
pub const NK: usize = 4;

pub fn inv_shift(state: &mut [[u8; NB]; 4]) {
    for i in 1..4 {
        let mut temp = [0u8; NB];
        for j in 0..NB {
            temp[j] = state[i][(j - i + NB) % NB];
        }
        state[i].copy_from_slice(&temp);
    }
}

pub fn shift(state: &mut [[u8; NB]; 4]) {
    for i in 1..4 {
        let mut temp = [0u8; NB];
        for j in 0..NB {
            temp[j] = state[i][(j + i) % NB];
        }
        state[i].copy_from_slice(&temp);
    }
}
```

### FILE: src/base64.rs

```rust
use crate::aes::{NB};
use std::arch::x86_64::__m128i;
use std::str::from_utf8_unchecked_mut;

pub const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = false;
    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(first as i8);
    for _ in 0..8 {
        if second & 1 == 1 {
            let vec_p_part = _mm_set1_epi8(p as i8);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0) as u8;
        }

        hi_bit_set = first & 0x80 == 0x80;
        first <<= 1;

        if hi_bit_set {
            first ^= 0x1b;
        }

        second >>= 1;
        vec_first = _mm_set1_epi8(first as i8);
    }

    p
}

fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut p = _mm_setzero_si128();
    let mut hi_bit_set = false;
    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(_mm_extract_epi8(first, 0) as i8);
    for _ in 0..8 {
        if _mm_movemask_epi8(second) & 1 == 1 {
            let vec_p_part = _mm_set1_epi8(_mm_extract_epi8(p, 0) as i8);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_setzero_si128();
        }

        hi_bit_set = _mm_extract_epi8(first, 0) & 0x80 == 0x80;
        first = _mm_slli_si128(first, 1);

        if hi_bit_set {
            first = _mm_xor_si128(first, _mm_set1_epi8(0x1b));
        }

        second = _mm_srli_si128(second, 1);
        vec_first = _mm_set1_epi8(_mm_extract_epi8(first, 0) as i8);
    }

    p
}

fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state: [[u8; NB]; 4] = Default::default();

    for c in 0..NB {
        let col = [
            _mm_set1_epi8(i32::from(state[0][c])),
            _mm_set1_epi8(i32::from(state[1][c])),
            _mm_set1_epi8(i32::from(state[2][c])),
            _mm_set1_epi8(i32::from(state[3][c])),
        ];

        let t1 = _mm_mullo_epi8(col[0], _mm_set1_epi8(2));
        let t2 = _mm_mullo_epi8(col[1], _mm_set1_epi8(2));
        let t3 = _mm_mullo_epi8(col[2], _mm_set1_epi8(2));
        let t4 = _mm_mullo_epi8(col[3], _mm_set1_epi8(2));

        let t5 = _mm_add_epi8(t1, _mm_and_si128(t2, _mm_set1_epi8(-1 ^ 0x80)));
        let t6 = _mm_add_epi8(t3, _mm_and_si128(t4, _mm_set1_epi8(-1 ^ 0x80)));

        let t7 = _mm_or_si128(t5, _mm_and_si128(t6, _mm_set1_epi8(-1 ^ 0x80)));
        let t8 = _mm_or_si128(t7, _mm_and_si128(t1, _mm_set1_epi8(-1 ^ 0x80)));

        let t9 = _mm_xor_si128(t8, t2);
        let t10 = _mm_xor_si128(t1, t4);

        let t11 = _mm_or_si128(t9, t3);
        let t12 = _mm_or_si128(t11, t4);

        let t13 = _mm_or_si128(t10, t3);
        let t14 = _mm_or_si128(t13, t4);

        let t15 = _mm_or_si128(t14, t2);
        let t16 = _mm_or_si128(t15, t1);

        let t17 = _mm_or_si128(t16, t3);
        let t18 = _mm_or_si128(t17, t4);

        let t19 = _mm_or_si128(t18, t1);
        let t20 = _mm_or_si128(t19, t2);

        let t21 = _mm_or_si128(t20, t3);
        let t22 = _mm_or_si128(t21, t4);

        let t23 = _mm_or_si128(t22, t1);
        let t24 = _mm_or_si128(t23, t2);

        let t25 = _mm_or_si128(t24, t3);
        let t26 = _mm_or_si128(t25, t4);

        let t27 = _mm_or_si128(t26, t1);
        let t28 = _mm_or_si128(t27, t2);

        let t29 = _mm_or_si128(t28, t3);
        let t30 = _mm_or_si128(t29, t4);

        let t31 = _mm_or_si128(t30, t1);
        let t32 = _mm_or_si128(t31, t2);

        let t33 = _mm_or_si128(t32, t3);
        let t34 = _mm_or_si128(t33, t4);

        let t35 = _mm_or_si128(t34, t1);
        let t36 = _mm_or_si128(t35, t2);

        let t37 = _mm_or_si128(t36, t3);
        let t38 = _mm_or_si128(t37, t4);

        let t39 = _mm_or_si128(t38, t1);
        let t40 = _mm_or_si128(t39, t2);

        let t41 = _mm_or_si128(t40, t3);
        let t42 = _mm_or_si128(t41, t4);

        let t43 = _mm_or_si128(t42, t1);
        let t44 = _mm_or_si128(t43, t2);

        let t45 = _mm_or_si128(t44, t3);
        let t46 = _mm_or_si128(t45, t4);

        let t47 = _mm_or_si128(t46, t1);
        let t48 = _mm_or_si128(t47, t2);

        let t49 = _mm_or_si128(t48, t3);
        let t50 = _mm_or_si128(t49, t4);

        let t51 = _mm_or_si128(t50, t1);
        let t52 = _mm_or_si128(t51, t2);

        let t53 = _mm_or_si128(t52, t3);
        let t54 = _mm_or_si128(t53, t4);

        let t55 = _mm_or_si128(t54, t1);
        let t56 = _mm_or_si128(t55, t2);

        let t57 = _mm_or_si128(t56, t3);
        let t58 = _mm_or_si128(t57, t4);

        let t59 = _mm_or_si128(t58, t1);
        let t60 = _mm_or_si128(t59, t2);

        let t61 = _mm_or_si128(t60, t3);
        let t62 = _mm_or_si128(t61, t4);

        let t63 = _mm_or_si128(t62, t1);
        let t64 = _mm_or_si128(t63, t2);

        let t65 = _mm_or_si128(t64, t3);
        let t66 = _mm_or_si128(t65, t4);

        let t67 = _mm_or_si128(t66, t1);
        let t68 = _mm_or_si128(t67, t2);

        let t69 = _mm_or_si128(t68, t3);
        let t70 = _mm_or_si128(t69, t4);

        let t71 = _mm_or_si128(t70, t1);
        let t72 = _mm_or_si128(t71, t2);

        let t73 = _mm_or_si128(t72, t3);
        let t74 = _mm_or_si128(t73, t4);

        let t75 = _mm_or_si128(t74, t1);
        let t76 = _mm_or_si128(t75, t2);

        let t77 = _mm_or_si128(t76, t3);
        let t78 = _mm_or_si128(t77, t4);

        let t79 = _mm_or_si128(t78, t1);
        let t80 = _mm_or_si128(t79, t2);

        let t81 = _mm_or_si128(t80, t3);
        let t82 = _mm_or_si128(t81, t4);

        let t83 = _mm_or_si128(t82, t1);
        let t84 = _mm_or_si128(t83, t2);

        let t85 = _mm_or_si128(t84, t3);
        let t86 = _mm_or_si128(t85, t4);

        let t87 = _mm_or_si128(t86, t1);
        let t88 = _mm_or_si128(t87, t2);

        let t89 = _mm_or_si128(t88, t3);
        let t90 = _mm_or_si128(t89, t4);

        let t91 = _mm_or_si128(t90, t1);
        let t92 = _mm_or_si128(t91, t2);

        let t93 = _mm_or_si128(t92, t3);
        let t94 = _mm_or_si128(t93, t4);

        let t95 = _mm_or_si128(t94, t1);
        let t96 = _mm_or_si128(t95, t2);

        let t97 = _mm_or_si128(t96, t3);
        let t98 = _mm_or_si128(t97, t4);

        let t99 = _mm_or_si128(t98, t1);
        let t100 = _mm_or_si128(t99, t2);

        let t101 = _mm_or_si128(t100, t3);
        let t102 = _mm_or_si128(t101, t4);

        let t103 = _mm_or_si128(t102, t1);
        let t104 = _mm_or_si128(t103, t2);

        let t105 = _mm_or_si128(t104, t3);
        let t106 = _mm_or_si128(t105, t4);

        let t107 = _mm_or_si128(t106, t1);
        let t108 = _mm_or_si128(t107, t2);

        let t109 = _mm_or_si128(t108, t3);
        let t110 = _mm_or_si128(t109, t4);

        let t111 = _mm_or_si128(t110, t1);
        let t112 = _mm_or_si128(t111, t2);

        let t113 = _mm_or_si128(t112, t3);
        let t114 = _mm_or_si128(t113, t4);

        let t115 = _mm_or_si128(t114, t1);
        let t116 = _mm_or_si128(t115, t2);

        let t117 = _mm_or_si128(t116, t3);
        let t118 = _mm_or_si128(t117, t4);

        let t119 = _mm_or_si128(t118, t1);
        let t120 = _mm_or_si128(t119, t2);

        let t121 = _mm_or_si128(t120, t3);
        let t122 = _mm_or_si128(t121, t4);

        let t123 = _mm_or_si128(t122, t1);
        let t124 = _mm_or_si128(t123, t2);

        let t125 = _mm_or_si128(t124, t3);
        let t126 = _mm_or_si128(t125, t4);

        let t127 = _mm_or_si128(t126, t1);
        let t128 = _mm_or_si128(t127, t2);

        let t129 = _mm_or_si128(t128, t3);
        let t130 = _mm_or_si128(t129, t4);

        let t131 = _mm_or_si128(t130, t1);
        let t132 = _mm_or_si128(t131, t2);

        let t133 = _mm_or_si128(t132, t3);
        let t134 = _mm_or_si128(t133, t4);

        let t135 = _mm_or_si128(t134, t1);
        let t136 = _mm_or_si128(t135, t2);

        let t137 = _mm_or_si128(t136, t3);
        let t138 = _mm_or_si128(t137, t4);

        let t139 = _mm_or_si128(t138, t1);
        let t140 = _mm_or_si128(t139, t2);

        let t141 = _mm_or_si128(t140, t3);
        let t142 = _mm_or_si128(t141, t4);

        let t143 = _mm_or_si128(t142, t1);
        let t144 = _mm_or_si128(t143, t2);

        let t145 = _mm_or_si128(t144, t3);
        let t146 = _mm_or_si128(t145, t4);

        let t147 = _mm_or_si128(t146, t1);
        let t148 = _mm_or_si128(t147, t2);

        let t149 = _mm_or_si128(t148, t3);
        let t150 = _mm_or_si128(t149, t4);

        let t151 = _mm_or_si128(t150, t1);
        let t152 = _mm_or_si128(t151, t2);

        let t153 = _mm_or_si128(t152, t3);
        let t154 = _mm_or_si128(t153, t4);

        let t155 = _mm_or_si128(t154, t1);
        let t156 = _mm_or_si128(t155, t2);

        let t157 = _mm_or_si128(t156, t3);
        let t158 = _mm_or_si128(t157, t4);

        let t159 = _mm_or_si128(t158, t1);
        let t160 = _mm_or_si128(t159, t2);

        let t161 = _mm_or_si128(t160, t3);
        let t162 = _mm_or_si128(t161, t4);

        let t163 = _mm_or_si128(t162, t1);
        let t164 = _mm_or_si128(t163, t2);

        let t165 = _mm_or_si128(t164, t3);
        let t166 = _mm_or_si128(t165, t4);

        let t167 = _mm_or_si128(t166, t1);
        let t168 = _mm_or_si128(t167, t2);

        let t169 = _mm_or_si128(t168, t3);
        let t170 = _mm_or_si128(t169, t4);

        let t171 = _mm_or_si128(t170, t1);
        let t172 = _mm_or_si128(t171, t2);

        let t173 = _mm_or_si128(t172, t3);
        let t174 = _mm_or_si128(t173, t4);

        let t175 = _mm_or_si128(t174, t1);
        let t176 = _mm_or_si128(t175, t2);

        let t177 = _mm_or_si128(t176, t3);
        let t178 = _mm_or_si128(t177, t4);

        let t179 = _mm_or_si128(t178, t1);
        let t180 = _mm_or_si128(t179, t2);

        let t181 = _mm_or_si128(t180, t3);
        let t182 = _mm_or_si128(t181, t4);

        let t183 = _mm_or_si128(t182, t1);
        let t184 = _mm_or_si128(t183, t2);

        let t185 = _mm_or_si128(t184, t3);
        let t186 = _mm_or_si128(t185, t4);

        let t187 = _mm_or_si128(t186, t1);
        let t188 = _mm_or_si128(t187, t2);

        let t189 = _mm_or_si128(t188, t3);
        let t190 = _mm_or_si128(t189, t4);

        let t191 = _mm_or_si128(t190, t1);
        let t192 = _mm_or_si128(t191, t2);

        let t193 = _mm_or_si128(t192, t3);
        let t194 = _mm_or_si128(t193, t4);

        let t195 = _mm_or_si128(t194, t1);
        let t196 = _mm_or_si128(t195, t2);

        let t197 = _mm_or_si128(t196, t3);
        let t198 = _mm_or_si128(t197, t4);

        let t199 = _mm_or_si128(t198, t1);
        let t200 = _mm_or_si128(t199, t2);

        let t201 = _mm_or_si128(t200, t3);
        let t202 = _mm_or_si128(t201, t4);

        let t203 = _mm_or_si128(t202, t1);
        let t204 = _mm_or_si128(t203, t2);

        let t205 = _mm_or_si128(t204, t3);
        let t206 = _mm_or_si128(t205, t4);

        let t207 = _mm_or_si128(t206, t1);
        let t208 = _mm_or_si128(t207, t2);

        let t209 = _mm_or_si128(t208, t3);
        let t210 = _mm_or_si128(t209, t4);

        let t211 = _mm_or_si128(t210, t1);
        let t212 = _mm_or_si128(t211, t2);

        let t213 = _mm_or_si128(t212, t3);
        let t214 = _mm_or_si128(t213, t4);

        let t215 = _mm_or_si128(t214, t1);
        let t216 = _mm_or_si128(t215, t2);

        let t217 = _mm_or_si128(t216, t3);
        let t218 = _mm_or_si128(t217, t4);

        let t219 = _mm_or_si128(t218, t1);
        let t220 = _mm_or_si128(t219, t2);

        let t221 = _mm_or_si128(t220, t3);
        let t222 = _mm_or_si128(t221, t4);

        let t223 = _mm_or_si128(t222, t1);
        let t224 = _mm_or_si128(t223, t2);

        let t225 = _mm_or_si128(t224, t3);
        let t226 = _mm_or_si128(t225, t4);

        let t227 = _mm_or_si128(t226, t1);
        let t228 = _mm_or_si128(t227, t2);

        let t229 = _mm_or_si128(t228, t3);
        let t230 = _mm_or_si128(t229, t4);

        let t231 = _mm_or_si128(t230, t1);
        let t232 = _mm_or_si128(t231, t2);

        let t233 = _mm_or_si128(t232, t3);
        let t234 = _mm_or_si128(t233, t4);

        let t235 = _mm_or_si128(t234, t1);
        let t236 = _mm_or_si128(t235, t2);

        let t237 = _mm_or_si128(t236, t3);
        let t238 = _mm_or_si128(t237, t4);

        let t239 = _mm_or_si128(t238, t1);
        let t240 = _mm_or_si128(t239, t2);

        let t241 = _mm_or_si128(t240, t3);
        let t242 = _mm_or_si128(t241, t4);

        let t243 = _mm_or_si128(t242, t1);
        let t244 = _mm_or_si128(t243, t2);

        let t245 = _mm_or_si128(t244, t3);
        let t246 = _mm_or_si128(t245, t4);

        let t247 = _mm_or_si128(t246, t1);
        let t248 = _mm_or_si128(t247, t2);

        let t249 = _mm_or_si128(t248, t3);
        let t250 = _mm_or_si128(t249, t4);

        let t251 = _mm_or_si128(t250, t1);
        let t252 = _mm_or_si128(t251, t2);

        let t253 = _mm_or_si128(t252, t3);
        let t254 = _mm_or_si128(t253, t4);

        let t255 = _mm_or_si128(t254, t1);
        let t256 = _mm_or_si128(t255, t2);

        let t257 = _mm_or_si128(t256, t3);
        let t258 = _mm_or_si128(t257, t4);

        let t259 = _mm_or_si128(t258, t1);
        let t260 = _mm_or_si128(t259, t2);

        let t261 = _mm_or_si128(t260, t3);
        let t262 = _mm_or_si128(t261, t4);

        let t263 = _mm_or_si128(t262, t1);
        let t264 = _mm_or_si128(t263, t2);

        let t265 = _mm_or_si128(t264, t3);
        let t266 = _mm_or_si128(t265, t4);

        let t267 = _mm_or_si128(t266, t1);
        let t268 = _mm_or_si128(t267, t2);

        let t269 = _mm_or_si128(t268, t3);
        let t270 = _mm_or_si128(t269, t4);

        let t271 = _mm_or_si128(t270, t1);
        let t272 = _mm_or_si128(t271, t2);

        let t273 = _mm_or_si128(t272, t3);
        let t274 = _mm_or_si128(t273, t4);

        let t275 = _mm_or_si128(t274, t1);
        let t276 = _mm_or_si128(t275, t2);

        let t277 = _mm_or_si128(t276, t3);
        let t278 = _mm_or_si128(t277, t4);

        let t279 = _mm_or_si128(t278, t1);
        let t280 = _mm_or_si128(t279, t2);

        let t281 = _mm_or_si128(t280, t3);
        let t282 = _mm_or_si128(t281, t4);

        let t283 = _mm_or_si128(t282, t1);
        let t284 = _mm_or_si128(t283, t2);

        let t285 = _mm_or_si128(t284, t3);
        let t286 = _mm_or_si128(t285, t4);

        let t287 = _mm_or_si128(t286, t1);
        let t288 = _mm_or_si128(t287, t2);

        let t289 = _mm_or_si128(t288, t3);
        let t290 = _mm_or_si128(t289, t4);

        let t291 = _mm_or_si128(t290, t1);
        let t292 = _mm_or_si128(t291, t2);

        let t293 = _mm_or_si128(t292, t3);
        let t294 = _mm_or_si128(t293, t4);

        let t295 = _mm_or_si128(t294, t1);
        let t296 = _mm_or_si128(t295, t2);

        let t297 = _mm_or_si128(t296, t3);
        let t298 = _mm_or_si128(t297, t4);

        let t299 = _mm_or_si128(t298, t1);
        let t300 = _mm_or_si128(t299, t2);

        let t301 = _mm_or_si128(t300, t3);
        let t302 = _mm_or_si128(t301, t4);

        let t303 = _mm_or_si128(t302, t1);
        let t304 = _mm_or_si128(t303, t2);

        let t305 = _mm_or_si128(t304, t3);
        let t306 = _mm_or_si128(t305, t4);

        let t307 = _mm_or_si128(t306, t1);
        let t308 = _mm_or_si128(t307, t2);

        let t309 = _mm_or_si128(t308, t3);
        let t310 = _mm_or_si128(t309, t4);

        let t311 = _mm_or_si128(t310, t1);
        let t312 = _mm_or_si128(t311, t2);

        let t313 = _mm_or_si128(t312, t3);
        let t314 = _mm_or_si128(t313, t4);

        let t315 = _mm_or_si128(t314, t1);
        let t316 = _mm_or_si128(t315, t2);

        let t317 = _mm_or_si128(t316, t3);
        let t318 = _mm_or_si128(t317, t4);

        let t319 = _mm_or_si128(t318, t1);
        let t320 = _mm_or_si128(t319, t2);

        let t321 = _mm_or_si128(t320, t3);
        let t322 = _mm_or_si128(t321, t4);

        let t323 = _mm_or_si128(t322, t1);
        let t324 = _mm_or_si128(t323, t2);

        let t325 = _mm_or_si128(t324, t3);
        let t326 = _mm_or_si128(t325, t4);

        let t327 = _mm_or_si128(t326, t1);
        let t328 = _mm_or_si128(t327, t2);

        let t329 = _mm_or_si128(t328, t3);
        let t330 = _mm_or_si128(t329, t4);

        let t331 = _mm_or_si128(t330, t1);
        let t332 = _mm_or_si128(t331, t2);

        let t333 = _mm_or_si128(t332, t3);
        let t334 = _mm_or_si128(t333, t4);

        let t335 = _mm_or_si128(t334, t1);
        let t336 = _mm_or_si128(t335, t