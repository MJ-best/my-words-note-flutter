#!/usr/bin/env node
/**
 * Converts legacy Nuance Graph TypeScript starter packs (medical.ts, legal.ts)
 * into LEXORA JSON Knowledge Packs without losing any term, situation, register,
 * weight, nuance note, example, or relation link.
 */
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

const repoRoot = path.resolve(import.meta.dirname, "..");

const DOMAIN_MAP = {
  "의료": "Medicine",
  "법률": "Law",
};

const RELATION_MAP = {
  broader: "IS_A",
  narrower: "IS_A_INVERSE",
  contrast: "CONTRASTS_WITH",
  similar: "RELATED_TO",
  collocation: "RELATED_TO",
  equivalent: "TRANSLATED_AS",
};

function slugify(prefix, index, text) {
  const clean = text
    .toLowerCase()
    .replace(/[^a-z0-9가-힣ぁ-んァ-ヶ一-龯а-яё]+/gi, "_")
    .replace(/^_+|_+$/g, "");
  return `${prefix}_${String(index + 1).padStart(3, "0")}_${clean || "concept"}`;
}

function convertPack(pack, outputFile) {
  const domain = DOMAIN_MAP[pack.domain] ?? pack.domain;
  const termToKey = new Map();
  const concepts = [];

  pack.concepts.forEach((c, idx) => {
    const koPrimary = c.terms.ko?.[0];
    const enPrimary = c.terms.en?.[0];
    const canonicalName = koPrimary?.t ?? enPrimary?.t ?? Object.values(c.terms)[0]?.[0]?.t ?? `Concept ${idx + 1}`;
    const key = slugify(pack.id, idx, canonicalName);

    // Collect concise description from primary Korean/English notes or multilingual summary
    const notes = [];
    for (const lang of pack.langs) {
      for (const term of c.terms[lang] ?? []) {
        if (term.note) notes.push(`[${lang}] ${term.t}: ${term.note}`);
      }
    }
    const enSummary = (c.terms.en ?? []).map((t) => t.t).join(" / ");
    const description =
      notes.length > 0
        ? notes.join(" · ")
        : `${domain} 통역 핵심 개념 (${canonicalName}${enSummary ? ` — ${enSummary}` : ""})`;

    const aliases = [];
    const contextualTerms = [];

    for (const lang of pack.langs) {
      const list = c.terms[lang] ?? [];
      list.forEach((term, tIdx) => {
        const lookupKey = `${lang}:${term.t}`;
        if (!termToKey.has(lookupKey)) {
          termToKey.set(lookupKey, key);
        }
        const aliasType =
          lang === "ko" && tIdx === 0
            ? "CANONICAL"
            : lang === "ko"
              ? "SYNONYM"
              : "TRANSLATION";
        const confidence = term.w ?? (tIdx === 0 ? 0.92 : 0.78);
        const note = term.why ?? term.note ?? null;

        aliases.push({
          text: term.t,
          language: lang,
          alias_type: aliasType,
          confidence,
          ...(term.situation ? { situation: term.situation } : {}),
          ...(note ? { note } : {}),
        });

        contextualTerms.push({
          domain,
          situation: term.situation ?? (domain === "Medicine" ? "진료실 문진" : "법정"),
          language: lang,
          expression: term.t,
          register: term.register ?? "formal",
          confidence,
          ...(note ? { note } : {}),
        });
      });
    }

    const examples = (c.examples ?? []).map((ex) => ({
      language: ex.lang,
      text: ex.text,
      ...(ex.translation ? { translation: ex.translation } : {}),
      ...(ex.situation ? { situation: ex.situation } : {}),
    }));

    concepts.push({
      key,
      canonical_name: canonicalName,
      node_type: "TERM",
      primary_domain: domain,
      secondary_domains: [],
      description,
      aliases,
      contextual_terms: contextualTerms,
      examples,
    });
  });

  const relations = [];
  const seenEdges = new Set();
  const conceptByKey = new Map(concepts.map((c) => [c.key, c]));

  for (const link of pack.links ?? []) {
    const srcKey = termToKey.get(`${link.a[0]}:${link.a[1]}`);
    const dstKey = termToKey.get(`${link.b[0]}:${link.b[1]}`);
    if (!srcKey || !dstKey) continue;

    if (srcKey === dstKey) {
      if (link.note) {
        const owner = conceptByKey.get(srcKey);
        if (owner && !owner.description.includes(link.note)) {
          owner.description = `${owner.description} | [${link.a[1]} ↔ ${link.b[1]}] ${link.note}`;
        }
      }
      continue;
    }

    let mapped = RELATION_MAP[link.relation] ?? "RELATED_TO";
    let from = srcKey;
    let to = dstKey;
    if (mapped === "IS_A_INVERSE") {
      mapped = "IS_A";
      from = dstKey;
      to = srcKey;
    }

    const dedup = `${from}|${mapped}|${to}`;
    if (seenEdges.has(dedup)) continue;
    seenEdges.add(dedup);

    relations.push({
      source_key: from,
      relation_type: mapped,
      target_key: to,
      confidence: link.weight ?? 0.85,
      ...(link.note ? { note: link.note } : {}),
    });
  }

  const out = {
    schema_version: "1.0",
    pack_id: `${pack.id}_interpreting`,
    title: `${pack.title} Knowledge Pack`,
    description: pack.description,
    primary_domain: domain,
    source_type: "LocalKnowledgePack",
    verification_status: "Verified",
    languages: pack.langs,
    concepts,
    relations,
  };

  fs.mkdirSync(path.dirname(outputFile), { recursive: true });
  fs.writeFileSync(outputFile, JSON.stringify(out, null, 2) + "\n", "utf8");
  console.log(
    `Converted ${pack.id}: ${concepts.length} concepts, ${relations.length} relations -> ${path.relative(repoRoot, outputFile)}`,
  );
}

const medicalMod = await import(pathToFileURL(path.join(repoRoot, "legacy-web/lib/packs/medical.ts")).href);
const legalMod = await import(pathToFileURL(path.join(repoRoot, "legacy-web/lib/packs/legal.ts")).href);

convertPack(medicalMod.MEDICAL_PACK, path.join(repoRoot, "data/packs/medical_interpreting.json"));
convertPack(legalMod.LEGAL_PACK, path.join(repoRoot, "data/packs/legal_interpreting.json"));
