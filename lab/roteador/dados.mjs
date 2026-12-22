// Monta o conjunto de dados: trechos dos SKILL.md, frases de gatilho e, se existir, o teste real (dados/reais.json).
// Saída: dados/textos.json e dados/embeddings.f32 (uma linha de 768 floats por texto).
import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import { pipeline } from "@huggingface/transformers";

const raiz = path.join(os.homedir(), ".agents/skills"), textos = [], skills = [];
for (const nome of fs.readdirSync(raiz).sort()) {
  const f = path.join(raiz, nome, "SKILL.md");
  if (!fs.existsSync(f)) continue;
  const t = fs.readFileSync(f, "utf8").replace(/\r/g, ""), fm = t.match(/^---\n([\s\S]*?)\n---\n?/), linhas = (fm?.[1] ?? "").split("\n");
  const at = linhas.findIndex((l) => l.startsWith("description:"));
  let fim = at + 1;
  while (fim < linhas.length && !/^[\w-]+:/.test(linhas[fim])) fim++;
  const desc = linhas.slice(at, fim).join(" ").replace(/^description:\s*[>|]?-?\s*/, "").replace(/\s+/g, " ").trim();
  skills.push({ nome, kb: Buffer.byteLength(t) / 1024, desc_kb: /disable-model-invocation:\s*true/.test(t) ? 0 : Buffer.byteLength(desc) / 1024 });
  textos.push({ tipo: "desc", skills: [nome], texto: desc });
  // Trechos de ~700 caracteres quebrados em parágrafo, sem o nome da skill (senão a rede cola).
  const corpo = t.slice(fm?.[0].length ?? 0).replaceAll(nome, "esta skill");
  let buf = "";
  const solta = () => { if (buf.trim().length > 120) textos.push({ tipo: "trecho", skills: [nome], texto: buf.trim() }); buf = ""; };
  for (const p of corpo.split(/\n{2,}/)) { if (buf.length + p.length > 700) solta(); buf += (buf ? "\n\n" : "") + p.slice(0, 1400); }
  solta();
}
let atual = "";
for (const l of fs.readFileSync("frases.txt", "utf8").split(/\r?\n/)) {
  if (l.startsWith("# ")) atual = l.slice(2).trim();
  else if (l.trim()) { if (atual !== "nenhuma" && !skills.some((s) => s.nome === atual)) throw new Error("skill desconhecida: " + atual); textos.push({ tipo: "frase", skills: [atual], texto: l.trim() }); }
}
if (fs.existsSync("dados/reais.json")) for (const r of JSON.parse(fs.readFileSync("dados/reais.json", "utf8"))) textos.push({ tipo: "real", skills: r.skills, texto: r.texto });

const extrair = await pipeline("feature-extraction", "Xenova/multilingual-e5-base", { dtype: "q8" });
const saida = [];
for (let i = 0; i < textos.length; i += 16) {
  const e = await extrair(textos.slice(i, i + 16).map((t) => "query: " + t.texto), { pooling: "mean", normalize: true });
  saida.push(Buffer.from(Float32Array.from(e.data).buffer));
}
fs.writeFileSync("dados/embeddings.f32", Buffer.concat(saida));
fs.writeFileSync("dados/textos.json", JSON.stringify({ skills, textos }));
console.log(skills.length, "skills;", Object.entries(Object.groupBy(textos, (t) => t.tipo)).map(([k, v]) => `${v.length} ${k}`).join(", "));
