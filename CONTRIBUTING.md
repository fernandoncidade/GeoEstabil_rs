# Guia de Contribuição / Contributing Guide — GeoEstabil

<p align="center">
  <b>Selecione o idioma / Select language:</b><br>
  <a href="#ptbr">🇧🇷 Português (BR)</a> | <a href="#enus">🇺🇸 English (US)</a>
</p>

---

## <a id="ptbr"></a>🇧🇷 Português (BR)

<details>
<summary><b>Clique para expandir / recolher o guia de contribuição em português</b></summary><br>

# GeoEstabil — Diretrizes para Contribuição e Comunidade

**Versão:** `2026.12.1.0`  
**Data:** `1 de dezembro de 2026`  
**Autor e Mantenedor:** Fernando Nillsson Cidade (`linceu_lighthouse@outlook.com`)  
**Licenciamento:** GNU AGPLv3 (Código-Fonte) / Direitos Reservados (`docs/` & ativos) / EULA Oficial Gratuito (Microsoft Store)  

---

### 1. Aviso Inicial ao Colaborador e Canal de Contato

> [!NOTE]
> **Aviso de Projeto Pessoal e Ritmo Voluntário:**  
> Este repositório é um projeto pessoal, técnico e educacional mantido pelo autor em seu ritmo próprio de pesquisa e estudo. Contribuições, relatos de problemas e Pull Requests são bem-vindos, mas a análise, resposta ou incorporação de código ocorrem de forma voluntária, **sem obrigação de urgência, SLA ou compromisso de merge**.  
> Eventual suporte ou contato relacionado ao projeto é feito **exclusivamente por e-mail (`linceu_lighthouse@outlook.com`)**, conforme a disponibilidade do mantenedor. Caso suas melhorias não sejam incorporadas de imediato, sinta-se plenamente livre e incentivado a manter, modificar e compartilhar suas alterações em seu próprio *fork* público sob a licença **GNU AGPLv3**.

---

### 2. Licenciamento, Compartilhamento e Modificação

O **GeoEstabil** segue uma **arquitetura híbrida de licenciamento**:
1. O código-fonte público no GitHub é licenciado sob a **GNU Affero General Public License v3 (`AGPL-3.0-only`, [`LICENSE`](LICENSE))**, preservando autoria e restrições nominais sob as Seções 7(c) e 7(e) (`"GeoEstabil™"`); manuais e ativos originais em `src/assets/`/`docs/` permanecem reservados ao autor;
2. O aplicativo gratuito distribuído na Microsoft Store é regido pelo **EULA Oficial** (`src/assets/EULA/`), pelas **Cláusulas de Limitação de Responsabilidade (CLC)** (`src/assets/CLC/`) e pelos Termos Padrão da loja (SALT).

Ao submeter qualquer contribuição voluntária ao repositório público (Issue ou Pull Request):
- Você certifica a autoria pelo **DCO (`Signed-off-by`)**, aceita o **[CLA (`docs/CLA.md`)](docs/CLA.md)** sob **GNU AGPLv3** e permite sua inclusão nas builds oficiais gratuitas do projeto;
- Respeite integralmente os direitos autorais das normas ABNT: **não copie textos integrais, tabelas protegidas ou reproduções literais de normas técnicas**.

---

### 3. Boas Práticas Técnicas de Contribuição

Para manter o projeto organizado e simples de compilar:
1. **Referência às Normas Técnicas (ABNT NBR 11682 / NBR 6122 / NBR 6118):**
   - Ao ajustar rotinas de cálculo em `src/engine/`, indique de forma objetiva a equação clássica ou referência bibliográfica adotada e adicione testes unitários em `tests/`;
   - Mantenha sempre o caráter acadêmico e experimental das mensagens, sem prometer certificação profissional automática.
2. **Qualidade em Rust (Edição 2024 / Cargo 1.100.0):**
   - Verifique se o código compila e passa nos testes locais antes de abrir um Pull Request:
     ```powershell
     cargo fmt --check
     cargo check --all-targets
     cargo test
     ```
3. **Privacidade Local (Local-First):**
   - Não introduza conexões de rede externas, telemetria, rastreamento ou chamadas a APIs remotas.

---

### 4. Como Enviar um Pull Request

1. Faça um *fork* do repositório oficial no GitHub;
2. Crie uma branch a partir de `main`:
   ```bash
   git checkout -b feature/melhoria-calculo
   ```
3. Implemente as alterações, escreva testes e execute `cargo fmt`;
4. Envie seus commits com descrição clara do que foi alterado;
5. Abra o Pull Request explicando o objetivo acadêmico/técnico da mudança e ciente de que a revisão ocorre conforme a disponibilidade do autor.

</details>

---

## <a id="enus"></a>🇺🇸 English (US)

<details>
<summary><b>Click to expand / collapse the contributing guide in English</b></summary><br>

# GeoEstabil — Contribution Guidelines & Community

**Version:** `2026.12.1.0`  
**Date:** `December 1, 2026`  
**Author & Maintainer:** Fernando Nillsson Cidade (`linceu_lighthouse@outlook.com`)  
**Licensing:** GNU AGPLv3 (Source Code) / Reserved Original Docs & Assets / Free Official EULA (Microsoft Store)  

---

### 1. Contributor Notice & Support Channel

> [!NOTE]
> **Personal Project Notice & Voluntary Pace:**  
> This repository is a personal, technical, and educational project maintained by the author at his own research and study pace. Contributions, issue reports, and Pull Requests are welcome; however, review, responses, and merging happen voluntarily **with no obligation of urgency, SLA, or merge commitment**.  
> Any support or project inquiry is handled **exclusively via email (`linceu_lighthouse@outlook.com`)**, according to the maintainer's availability. If your improvements are not merged immediately, you are completely free and encouraged to maintain, modify, and share your work in your own public fork under the **GNU AGPLv3** license.

---

### 2. Licensing, Sharing & Modification

**GeoEstabil** follows a **hybrid licensing architecture**:
1. Public source code on GitHub is licensed under **GNU Affero General Public License v3 (`AGPL-3.0-only`, [`LICENSE`](LICENSE))**, preserving attribution and Section 7(c)/(e) name/branding protections (`"GeoEstabil™"`); original docs and `src/assets/` remain copyright-reserved;
2. The free package distributed via the Microsoft Store is governed by our **Official EULA** (`src/assets/EULA/`), **Liability Limitation Clauses (CLC)** (`src/assets/CLC/`), and Microsoft Store SALT.

By submitting a voluntary contribution to this public repository (Issue or Pull Request):
- You certify authorship under **DCO (`Signed-off-by`)** and accept our **[CLA (`docs/CLA.md`)](docs/CLA.md#enus)** under **GNU AGPLv3**, permitting inclusion across official free project releases;
- Strictly respect ABNT copyright rules: **do not paste verbatim standard texts, protected tables, or literal standard reproductions**.

---

### 3. Good Engineering & Contribution Practices

To keep the repository organized and easy to build:
1. **Technical Standards References (ABNT NBR 11682 / NBR 6122 / NBR 6118):**
   - When modifying calculation routines in `src/engine/`, briefly document the classical equation or literature reference used and include unit tests under `tests/`;
   - Keep user-facing text strictly framed for academic study without promising automated engineering certification.
2. **Rust Code Quality (Edition 2024 / Cargo 1.100.0):**
   - Verify compilation and local tests before opening a Pull Request:
     ```powershell
     cargo fmt --check
     cargo check --all-targets
     cargo test
     ```
3. **Local-First Privacy:**
   - Do not introduce external network connections, telemetry, analytics tracking, or remote API calls.

---

### 4. How to Submit a Pull Request

1. Fork the official repository on GitHub;
2. Create a branch from `main`:
   ```bash
   git checkout -b feature/calculation-improvement
   ```
3. Implement your changes, add tests, and run `cargo fmt`;
4. Push commits with a clear summary of what changed;
5. Open the Pull Request describing the academic/technical goal while noting that reviews depend on maintainer availability.

</details>
