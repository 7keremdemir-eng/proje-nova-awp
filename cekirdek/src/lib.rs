//! Tarayıcı FPS çekirdeği. Kural: burada bellek ayırma yok (sabit diziler), rastgelelik tohumlu, trigonometri kendi
//! çokterimimiz; böylece tarayıcı ile sunucu aynı girdiden bit bit aynı sonucu üretir.
#![cfg_attr(all(target_arch = "wasm32", target_feature = "atomics"), feature(stdarch_wasm_atomic_wait))]
#![allow(static_mut_refs)]
pub mod anatomical_ik_physics;
pub mod biological_nervous_system;
pub mod iskelet;
pub mod mat;

pub mod netcode_sync;
pub mod wasm_ecs_core;
