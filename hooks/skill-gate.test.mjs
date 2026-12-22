// node --test hooks/
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import path from "node:path";
import { test } from "node:test";

const script = path.join(import.meta.dirname, "skill-gate.mjs");
let n = 0;

// Cada sessão nova começa sem skill carregada.
function sessao() {
  const session_id = `teste-${process.pid}-${n++}`;
  const manda = (e) => spawnSync("node", [script], { input: JSON.stringify({ session_id, ...e }), encoding: "utf8" }).stdout;
  return {
    grava: (file_path, agent_id) => manda({ hook_event_name: "PreToolUse", tool_name: "Write", tool_input: { file_path }, agent_id }),
    skill: (skill, agent_id) => manda({ hook_event_name: "PostToolUse", tool_name: "Skill", tool_input: { skill }, agent_id }),
    pede: (prompt) => manda({ hook_event_name: "UserPromptSubmit", prompt }),
  };
}
const barrou = (saida) => saida !== "" && JSON.parse(saida).hookSpecificOutput.permissionDecision === "deny";

test("motion e interface são obrigatórias; visual-direction não substitui", () => {
  const s = sessao();
  assert.ok(barrou(s.grava("C:\\app\\Tela.tsx")));
  s.skill("visual-direction");
  s.skill("interface");
  assert.match(s.grava("/app/Tela.tsx"), /Skill: `motion`\./);
  s.skill("motion");
  assert.ok(!barrou(s.grava("/app/Tela.tsx")));
});

test("motion com visual-direction, sem interface, não basta", () => {
  const s = sessao();
  s.skill("motion");
  s.skill("visual-direction");
  assert.match(s.grava("/app/estilo.css"), /Skill: `interface`\./);
});

test("código que não é tela passa direto", () => {
  const s = sessao();
  for (const f of ["/app/main.go", "/app/regra.ts", "/app/Tela.test.tsx", "/app/dist/x.css"]) assert.ok(!barrou(s.grava(f)), f);
});

test('"sem skill" libera só aquele pedido, e aviso de tarefa não derruba', () => {
  const s = sessao();
  s.pede("ajusta o botão, sem skill");
  s.pede("<task-notification>terminou</task-notification>");
  assert.ok(!barrou(s.grava("/app/Tela.tsx")));
  s.pede("agora faz a home");
  assert.ok(barrou(s.grava("/app/Tela.tsx")));
});

test("subagente precisa carregar as próprias skills", () => {
  const s = sessao();
  s.skill("motion");
  s.skill("interface");
  assert.ok(barrou(s.grava("/app/Tela.tsx", "agente-1")));
});

test("cada tipo de arquivo pede a skill dele", () => {
  const s = sessao();
  for (const [f, skill] of [["/ios/Tela.swift", "swift"], ["C:\\app\\AGENTS.md", "agent-docs"], ["/app/README.md", "writing"]]) {
    assert.match(s.grava(f), new RegExp(`Skill: \`${skill}\`\\.`));
    s.skill(skill);
    assert.ok(!barrou(s.grava(f)), f);
  }
  assert.ok(!barrou(s.grava("/app/notas.md")));
});

test("pedido de verdade ganha lembrete; resposta curta e aviso automático, não", () => {
  const s = sessao();
  assert.match(s.pede("essa tela tá travando quando abro o menu"), /carregue-a antes de agir/);
  assert.equal(s.pede("boa, manda ver"), "");
  assert.equal(s.pede("<task-notification>a tarefa em segundo plano terminou</task-notification>"), "");
  assert.equal(s.pede("arruma o menu dessa tela, mas sem skill"), "");
});
