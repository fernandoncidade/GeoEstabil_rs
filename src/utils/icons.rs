// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2025-2026 Fernando Nillsson Cidade

use super::paths::resolver_caminho_asset;
use std::path::PathBuf;
use std::sync::OnceLock;

static ICON_DATA_CACHE: OnceLock<Option<egui::IconData>> = OnceLock::new();

pub fn obter_caminho_icone(nome: &str) -> Option<PathBuf> {
    resolver_caminho_asset(&format!("icons/{}", nome))
}

#[cfg(feature = "official-branding")]
fn decode_official_embedded_icon() -> Option<egui::IconData> {
    let embedded = include_bytes!("../assets/icons/geoestabil.ico");
    let img = image::load_from_memory(embedded).ok()?;
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    })
}

#[cfg(not(feature = "official-branding"))]
fn decode_official_embedded_icon() -> Option<egui::IconData> {
    None
}

pub fn carregar_icone_janela() -> Option<egui::IconData> {
    ICON_DATA_CACHE
        .get_or_init(|| {
            if let Some(path) = obter_caminho_icone("geoestabil.ico") {
                if let Ok(bytes) = std::fs::read(&path) {
                    if let Ok(img) = image::load_from_memory(&bytes) {
                        let rgba = img.to_rgba8();
                        let (width, height) = rgba.dimensions();
                        return Some(egui::IconData {
                            rgba: rgba.into_raw(),
                            width,
                            height,
                        });
                    }
                }
            }
            decode_official_embedded_icon()
        })
        .clone()
}
