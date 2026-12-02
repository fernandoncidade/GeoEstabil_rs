// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2025-2026 Fernando Nillsson Cidade

use crate::locale::translations::Localizer;
use crate::ui::theme::GeoEstabilTheme;
use crate::utils::paths::save_disclaimer_accepted;
use eframe::egui;

#[derive(Default)]
pub struct DisclaimerDialog {
    pub visible: bool,
    pub acknowledged: bool,
}

impl DisclaimerDialog {
    pub fn for_startup(should_show: bool) -> Self {
        Self {
            visible: should_show,
            acknowledged: false,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, localizer: &Localizer, dark_mode: bool) {
        if !self.visible {
            return;
        }

        let pt = localizer.is_pt();
        let title = if pt {
            "⚠ Aviso Obrigatório de Engenharia Civil e Geotecnia — Uso Auxiliar"
        } else {
            "⚠ Mandatory Civil & Geotechnical Engineering Notice — Auxiliary Use"
        };

        egui::Window::new(title)
            .collapsible(false)
            .resizable(true)
            .default_width(680.0)
            .default_height(460.0)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(if pt {
                        "Antes de prosseguir, leia atentamente os termos de responsabilidade técnica e operacional do GeoEstabil (aplicativo gratuito):"
                    } else {
                        "Before proceeding, please read carefully the technical and operational disclaimer governing GeoEstabil (free application):"
                    })
                    .strong()
                    .color(GeoEstabilTheme::warning_amber(dark_mode)),
                );
                ui.add_space(6.0);

                egui::Frame::new()
                    .fill(GeoEstabilTheme::card_bg(dark_mode))
                    .stroke(egui::Stroke::new(1.0, GeoEstabilTheme::panel_border(dark_mode)))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("geoestabil_disclaimer_scroll")
                            .max_height(290.0)
                            .show(ui, |ui| {
                                let points: &[&str] = if pt {
                                    &[
                                        "1. NÃO SUBSTITUI PROFISSIONAL HABILITADO: O GeoEstabil NÃO substitui Engenheiros Civis, Geotécnicos ou outros profissionais legalmente habilitados e credenciados perante o CREA/CAU (com emissão de ART/RRT nos termos das Leis Federais nº 5.194/1966, nº 6.496/1977 e nº 12.378/2010).",
                                        "2. NÃO É FERRAMENTA PROFISSIONAL DEFINITIVA: O software NÃO constitui ferramenta profissional plenamente validada, certificada, infalível ou adequada, por si só, para fundamentar decisões técnicas de engenharia ou segurança de obras.",
                                        "3. FINALIDADE DE ESTUDO E TESTES PRELIMINARES: Destina-se prioritariamente a estudos acadêmicos, experimentações computacionais, ensaios didáticos, verificações preliminares e comparação de resultados.",
                                        "4. PROIBIÇÃO COMO FERRAMENTA ÚNICA: NÃO deve ser utilizado como única ferramenta de cálculo, dimensionamento, estabilidade de taludes, muros de arrimo ou validação em projetos destinados à execução ou aplicação profissional real.",
                                        "5. RISCO DE ERROS E LIMITAÇÕES DE MODELAGEM: Pode conter erros de codificação, simplificações geométricas, inconsistências matemáticas, instabilidades de convergência e resultados incorretos em razão de seu estágio de desenvolvimento e ausência de validação profissional abrangente (fornecido \"NO ESTADO EM QUE SE ENCONTRA\" / AS IS).",
                                        "6. CONFERÊNCIA INDEPENDENTE OBRIGATÓRIA: Exige conferência manual independente integral de todos os cálculos, sondagens de campo (ABNT NBR 6484), validação dos resultados contra as normas aplicáveis (ABNT NBR 11682, NBR 6122 e NBR 6118) e uso complementar de ferramentas consolidadas na Engenharia Civil e Geotécnica.",
                                    ]
                                } else {
                                    &[
                                        "1. DOES NOT REPLACE LICENSED ENGINEERS: GeoEstabil does NOT replace legally licensed Civil or Geotechnical Engineers or qualified specialists authorized to issue technical responsibility records (ART/RRT pursuant to Brazilian Laws No. 5,194/1966, No. 6,496/1977, and No. 12,378/2010).",
                                        "2. NOT A FULLY VALIDATED PRODUCTION TOOL: This software is NOT a certified, infallible, or fully validated professional engineering tool suitable on its own to support definitive technical decisions or workplace safety.",
                                        "3. EDUCATIONAL & PRELIMINARY SCOPE: It is intended primarily for academic study, computational experiments, preliminary stability/wall checks, and result comparison.",
                                        "4. NEVER USE AS THE SOLE CALCULATION TOOL: It MUST NOT be used as the sole tool for slope stability, retaining-wall design, structural sizing, analysis, or validation in projects intended for real construction or professional execution.",
                                        "5. POTENTIAL CODING & MODELING DEFECTS: Because of its ongoing development stage and lack of comprehensive professional validation, the software may contain coding bugs, mathematical inconsistencies, modeling simplifications, convergence instabilities, and erroneous outputs (provided strictly \"AS IS\").",
                                        "6. MANDATORY INDEPENDENT VERIFICATION: Users must independently verify every calculation manually, conduct field borings (ABNT NBR 6484), validate outputs against governing standards (ABNT NBR 11682, NBR 6122, and NBR 6118), and rely on established Civil and Geotechnical Engineering software.",
                                    ]
                                };
                                for p in points {
                                    ui.label(
                                        egui::RichText::new(*p)
                                            .size(12.2)
                                            .color(GeoEstabilTheme::text_primary(dark_mode)),
                                    );
                                    ui.add_space(6.0);
                                }
                            });
                    });

                ui.add_space(8.0);
                ui.checkbox(
                    &mut self.acknowledged,
                    if pt {
                        "Li, compreendi e aceito assumir integralmente a conferência independente e os riscos de uso auxiliar."
                    } else {
                        "I have read, understood, and agree to perform independent verification and assume all auxiliary-use risks."
                    },
                );

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let accept_btn = egui::Button::new(if pt {
                        "✔ Concordo e Prosseguir"
                    } else {
                        "✔ Agree and Continue"
                    });
                    if ui.add_enabled(self.acknowledged, accept_btn).clicked() {
                        save_disclaimer_accepted();
                        self.visible = false;
                    }
                    if ui
                        .button(if pt {
                            "✖ Sair do Aplicativo"
                        } else {
                            "✖ Exit Application"
                        })
                        .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
    }
}
