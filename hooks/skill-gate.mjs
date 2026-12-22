// Trava das skills de tela: arquivo de UI só é gravado depois de `motion` e `interface`.
// Um script pros quatro eventos. O estado fica por sessão e por agente, porque cada subagente tem contexto próprio.
// Erro aqui dentro libera a gravação: hook quebrado não pode parar o trabalho.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const TELA = /\.(tsx|jsx|astro|css|scss|html)$/i;
const FORA = /(\.(test|spec|stories|gen)\.|[\\/](node_modules|dist|build|\.output|gen)[\\/])/i;
const OBRIGATORIAS = ["motion", "interface"];
const limpo = (s) => s.replace(/[^\w-]/g, "");

try {
  const e = JSON.parse(fs.readFileSync(0, "utf8"));
  const pasta = path.join(os.tmpdir(), "skill-gate", limpo(e.session_id));
  const agente = limpo(e.agent_id ?? "principal");
  const tem = (nome) => fs.existsSync(path.join(pasta, nome));
  const marca = (nome) => {
    fs.mkdirSync(pasta, { recursive: true });
    fs.writeFileSync(path.join(pasta, nome), "");
  };

  switch (e.hook_event_name) {
    case "UserPromptSubmit":
      // "sem skill" vale pro pedido em que aparece. Aviso automático de tarefa não conta como pedido novo.
      if (/^\s*</.test(e.prompt)) break;
      if (/\bsem\s+(as\s+|a\s+)?skills?\b/i.test(e.prompt)) marca("liberado");
      else fs.rmSync(path.join(pasta, "liberado"), { force: true });
      break;

    case "UserPromptExpansion":
      // `/motion` digitado não passa pela ferramenta Skill.
      marca(`${agente}.${limpo(e.command_name)}`);
      break;

    case "PostToolUse": {
      const lida = e.tool_name === "Skill" ? e.tool_input.skill : e.tool_input.file_path?.match(/([\w-]+)[\\/]SKILL\.md$/)?.[1];
      if (lida) marca(`${agente}.${limpo(lida)}`);
      break;
    }

    case "PreToolUse": {
      const arquivo = e.tool_input.file_path ?? "";
      if (!TELA.test(arquivo) || FORA.test(arquivo) || tem("liberado")) break;
      const falta = OBRIGATORIAS.filter((s) => !tem(`${agente}.${s}`)).map((s) => `\`${s}\``);
      if (!falta.length) break;
      const motivo =
        `Antes de gravar tela, carregue com a ferramenta Skill: ${falta.join(" e ")}. ` +
        "Se for página, layout ou estilo, carregue também `visual-direction`. Aplique o que elas pedem, ajuste o que ia gravar e grave de novo. " +
        'É regra do Gui, e só ele dispensa, escrevendo "sem skill" no pedido.';
      console.log(
        JSON.stringify({
          hookSpecificOutput: { hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: motivo },
        }),
      );
    }
  }
} catch (erro) {
  console.error("skill-gate:", erro.message);
}
