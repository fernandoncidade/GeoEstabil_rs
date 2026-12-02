# Arquitetura de Licenciamento / Licensing Architecture — GeoEstabil

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

---

## <a id="ptbr"></a>🇧🇷 Português (BR)

<details>
<summary><b>Clique para expandir / recolher o documento de licenciamento em Português</b></summary><br>

# GeoEstabil — Licenciamento, Direitos Reservados e Termos Gratuitos

**Versão:** `2026.12.1.0` (Cargo: `2026.12.1`)  
**Data:** `1 de dezembro de 2026`  
**Licença do Código-Fonte:** GNU Affero General Public License v3.0 (`GNU AGPLv3` / `AGPL-3.0-only`)  
**Autor e Titular dos Direitos Autorais:** Fernando Nillsson Cidade  
**Suporte (exclusivamente via e-mail, por disponibilidade e sem urgência):** `linceu_lighthouse@outlook.com`

---

## 1. Visão Geral da Arquitetura Híbrida de Licenciamento

O **GeoEstabil™** (`geoestabil.exe` e `geoestabil-cli.exe`) combina código aberto copyleft para o software com reserva expressa sobre documentação/identidade visual e termos gratuitos para o pacote oficial na Microsoft Store:

| Camada / Componente | Instrumento Jurídico | Direitos e Obrigações |
|---|---|---|
| **Código-Fonte (GitHub / Forks)** | [GNU AGPLv3](../LICENSE) (`AGPL-3.0-only`) | Liberdade para estudar, modificar, compilar, distribuir e comercializar código derivado sob reciprocidade copyleft (§13 AGPLv3) e preservação de créditos. |
| **Documentação, Textos & Ícones Originais (`docs/`, `src/assets/`)** | **Todos os Direitos Reservados** (`AVISO DE COPYRIGHT E MARCAS_pt_BR.txt`) | O código compila sem ativos reservados (`--no-default-features`). Forks devem produzir manuais, `EULA`, Política de Privacidade e marca próprios (Seções 7c/7e). |
| **Pacote Oficial na Microsoft Store (Gratuito)** | **EULA + CLC + SALT** ([EULA](../src/assets/EULA/EULA_pt_BR%20-%20GeoEstabil.txt), [CLC](../src/assets/CLC/CLC_pt_BR%20-%20GeoEstabil.txt)) | Aplicação **100% gratuita** para usuário final; precedência dos Termos Padrão da Microsoft Store (SALT); sem suporte nem cobertura de privacidade pela Microsoft. |
| **Contribuições Comunitárias (Pull Requests)** | **[CLA + DCO](CLA.md)** | Certificação de origem (`Signed-off-by`) e autorização para redistribuição tanto sob GNU AGPLv3 quanto no pacote oficial gratuito da Microsoft Store. |
| **Crates Rust Upstream, Fontes & SQLite** | MIT / Apache-2.0 / BSD / BSL-1.0 / ISC / Zlib / Unicode-3.0 / OFL-1.1 / Ubuntu-1.0 / Domínio Público | Atribuições preservadas em [`NOTICES`](../src/assets/NOTICES/NOTICE_pt_BR.txt) (`12` licenças auditadas; `self_cell` eleito sob `Apache-2.0`; SQLite em Domínio Público). |

---

## 2. Código-Fonte (GNU AGPLv3) e Fronteira Autoral (Seções 7c e 7e)

Todo o código-fonte em Rust (`src/`, `version/`) — abrangendo estabilidade de taludes (Fellenius, Bishop Simplificado, Janbu Simplificado via Rayon), empuxos e arrimos (Rankine, Coulomb, Hansen/Meyerhof), concreto armado didático (ref. NBR 6118), GUI `egui`/`wgpu`, SQLite local, memoriais HTML5/PDF/Markdown/SVG e CLI `geoestabil-cli.exe` — é licenciado sob **GNU Affero General Public License v3 (`AGPL-3.0-only`)**.

- Qualquer redistribuição ou disponibilização em rede (§13) de versão modificada mantém obrigatoriamente a **GNU AGPLv3** com oferta integral do código-fonte correspondente;
- Manuais (`README.md`, `MANUAL.md`, `docs/`), textos institucionais (`src/assets/`), logotipo e a marca não registrada **"GeoEstabil™"** permanecem reservados ao titular original (Lei nº 9.610/1998 e Convenção de Berna).

---

## 3. Pacote Oficial Gratuito (Microsoft Store), Suporte e Isenção ("AS IS")

O aplicativo publicado na **Microsoft Store (ID `9P9BDZ9RHRC7`)** é distribuído gratuitamente sob os Termos Padrão da Loja (**SALT**), o **EULA Oficial** e as **Cláusulas de Limitação de Responsabilidade e Escopo (CLC)**, em conjunto com a [Política de Privacidade 100% Local-First](privacy-policy.md).

> **Resumo Obrigatório (Uso Auxiliar e Responsabilidade Técnica):**  
> **1.** O GeoEstabil NÃO substitui Engenheiros Civis/Geotécnicos habilitados com emissão de ART/RRT (Leis nº 5.194/1966, nº 6.496/1977 e nº 12.378/2010).  
> **2.** NÃO constitui ferramenta profissional certificada ou validada para projetos definitivos em produção.  
> **3.** Destina-se prioritariamente a estudos acadêmicos, experimentações e comparações preliminares.  
> **4.** Nunca deve ser utilizado como ferramenta única de cálculo ou execução em obras (CP art. 256; CDC art. 39, VIII).  
> **5.** Pode apresentar erros algorítmicos, inconsistências matemáticas e limitações de modelagem (CC art. 392; AGPLv3 §§15–16; UCC § 2-316).  
> **6.** Exige conferência manual integral, sondagens (ABNT NBR 6484) e validação em softwares consolidados sob supervisão de profissional habilitado.  
> Suporte prestado **exclusivamente via e-mail (`linceu_lighthouse@outlook.com`)**, **conforme a disponibilidade e sem obrigação de urgência**.

---

## 4. Normas ABNT e Privacidade

As normas técnicas referenciadas (ABNT NBR 11682, NBR 6122, NBR 6118, NBR 6484 e correlatas) pertencem exclusivamente à **ABNT** (<https://www.abnt.org.br>); o software não reproduz textos normativos protegidos e não possui endosso da ABNT. Consulte a [Política de Privacidade](privacy-policy.md) para detalhes de LGPD, GDPR e ausência de telemetria.

</details>

---

## <a id="enus"></a>🇺🇸 English (US)

<details>
<summary><b>Click to expand / collapse the licensing document in English</b></summary><br>

# GeoEstabil — Licensing Architecture, Copyright Boundaries & Free Store Terms

**Version:** `2026.12.1.0` (Cargo: `2026.12.1`)  
**Date:** `December 1, 2026`  
**Source Code License:** GNU Affero General Public License v3.0 (`GNU AGPLv3` / `AGPL-3.0-only`)  
**Author & Copyright Holder:** Fernando Nillsson Cidade  
**Support (email only, by availability, no urgency):** `linceu_lighthouse@outlook.com`

---

## 1. Hybrid Licensing Architecture Overview

**GeoEstabil™** (`geoestabil.exe` and `geoestabil-cli.exe`) pairs copyleft open-source code licensing with copyright reservation over original docs/branding and clear free end-user terms for the Microsoft Store package:

| Layer / Component | Legal Instrument | Rights & Obligations |
|---|---|---|
| **Source Code (GitHub / Forks)** | [GNU AGPLv3](../LICENSE) (`AGPL-3.0-only`) | Freedom to study, modify, build, redistribute, and commercially offer derivatives under copyleft reciprocity (AGPLv3 §13) and authorship attribution. |
| **Original Docs, Institutional Texts & Icons (`docs/`, `src/assets/`)** | **All Rights Reserved** (`COPYRIGHT AND TRADEMARK NOTICE_en_US.txt`) | Source compiles cleanly without reserved assets (`--no-default-features`). Forks must supply own manuals, `EULA`, Privacy Policy, and branding (§§7c/7e). |
| **Official Microsoft Store Package (Free)** | **EULA + CLC + SALT** ([EULA](../src/assets/EULA/EULA_en_US%20-%20GeoEstabil.txt), [CLC](../src/assets/CLC/CLC_en_US%20-%20GeoEstabil.txt)) | **100% free** end-user binary; Microsoft Store Standard Application License Terms (SALT) prevail on conflict; Microsoft provides no support or privacy coverage. |
| **Community Contributions (Pull Requests)** | **[CLA + DCO](CLA.md#enus)** | Origin certification (`Signed-off-by`) and permission to distribute under both GNU AGPLv3 and the free official Microsoft Store package. |
| **Upstream Rust Crates, Fonts & SQLite** | MIT / Apache-2.0 / BSD / BSL-1.0 / ISC / Zlib / Unicode-3.0 / OFL-1.1 / Ubuntu-1.0 / Public Domain | Attributions preserved in [`NOTICES`](../src/assets/NOTICES/NOTICE_en_US.txt) (`12` audited licenses; `self_cell` elected as `Apache-2.0`; Public-Domain SQLite). |

---

## 2. Source Code License (GNU AGPLv3) & Authorship Boundary (Sections 7c & 7e)

All Rust source code (`src/`, `version/`) — covering slope stability solvers (Fellenius, Simplified Bishop, Simplified Janbu via Rayon), earth pressures and retaining walls (Rankine, Coulomb, Hansen/Meyerhof), didactic RC checks (NBR 6118 ref.), `egui`/`wgpu` UI, local SQLite storage, HTML5/PDF/Markdown/SVG exports, and `geoestabil-cli.exe` — is licensed under **GNU Affero General Public License v3 (`AGPL-3.0-only`)**.

- Any distribution or network deployment (§13) of modified source code must retain **GNU AGPLv3** and provide corresponding modified source code;
- Original manuals (`README.md`, `MANUAL.md`, `docs/`), institutional texts (`src/assets/`), logo assets, and the unregistered mark **"GeoEstabil™"** remain exclusively copyright-reserved to the original author (Brazilian Law No. 9,610/1998 and Berne Convention).

---

## 3. Official Free Microsoft Store Release, Support & Disclaimer ("AS IS")

The application published on the **Microsoft Store (Store ID `9P9BDZ9RHRC7`)** is distributed free of charge under the Store **SALT**, our **Official EULA**, and our **Liability Limitation Clauses (CLC)**, accompanied by our [100% Local-First Privacy Policy](privacy-policy.md#enus).

> **Mandatory Summary (Auxiliary Scope & Engineering Responsibility):**  
> **1.** GeoEstabil does NOT replace licensed Civil/Geotechnical Engineers authorized to file ART/RRT records (Laws No. 5,194/1966, No. 6,496/1977, and No. 12,378/2010).  
> **2.** It is NOT a certified, infallible, or validated production tool suitable for unsupervised real-world engineering decisions.  
> **3.** It is intended primarily for academic study, computational experiments, and preliminary checks.  
> **4.** Never use it as the sole calculation or validation tool on projects intended for execution (Penal Code Art. 256; CDC Art. 39, VIII).  
> **5.** It may contain coding defects, math inconsistencies, and modeling limitations (Civil Code Art. 392; AGPLv3 §§15–16; UCC § 2-316).  
> **6.** Requires complete manual verification, field borings (ABNT NBR 6484), and cross-checking with established market software under licensed supervision.  
> Technical support is provided **exclusively via email (`linceu_lighthouse@outlook.com`)**, **by availability and without obligation of urgency**.

---

## 4. ABNT Standards & Privacy

Referenced technical standards (ABNT NBR 11682, NBR 6122, NBR 6118, NBR 6484, and allied codes) belong exclusively to **ABNT** (<https://www.abnt.org.br>); the software distributes zero copyrighted standard texts and carries zero ABNT endorsement. See our [Privacy Policy](privacy-policy.md#enus) regarding LGPD, GDPR, and zero telemetry.

</details>
