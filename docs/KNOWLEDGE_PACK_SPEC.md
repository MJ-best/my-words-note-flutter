# LEXORA Knowledge Pack Specification (`v1.0`)

외부 **추가 도메인 단어 수집기(Collector)**를 별도로 개발할 때, 아래 JSON 규격(`.lexora-pack.json` 또는 `.json`)으로 출력하면 **앱 재빌드 없이** CLI와 iOS/macOS 앱에서 즉시 오프라인으로 가져올 수 있습니다.

- **CLI 가져오기**: `lexora pack ./finance_pack.lexora-pack.json`
- **iOS / macOS 앱 가져오기**: `Settings → Import External Domain Knowledge Pack (.json)`
- **멱등성 보장**: `pack_id + concept.key` 기준으로 결정적 UUIDv5를 생성하므로, 같은 팩의 업데이트 버전을 다시 가져와도 기존 노드가 중복 생성되지 않고 안전하게 갱신됩니다.

---

## JSON 스키마 예시

```json
{
  "schema_version": "1.0",
  "pack_id": "finance_interpreting",
  "title": "금융·자본시장 통역 Knowledge Pack",
  "description": "자산운용·채권·거시경제 회의용 다국어 전문 용어 팩",
  "primary_domain": "Finance",
  "source_type": "LocalKnowledgePack",
  "verification_status": "Verified",
  "languages": ["en", "ko", "ja"],
  "concepts": [
    {
      "key": "yield_curve_inversion",
      "canonical_name": "Yield Curve Inversion",
      "node_type": "CONCEPT",
      "primary_domain": "Finance",
      "secondary_domains": ["Business"],
      "description": "단기 국채 금리가 장기 국채 금리보다 높아지는 현상으로, 경기 침체 선행 신호로 자주 해석된다.",
      "aliases": [
        { "text": "Yield Curve Inversion", "language": "en", "alias_type": "CANONICAL", "confidence": 1.0 },
        { "text": "장단기 금리 역전", "language": "ko", "alias_type": "TRANSLATION", "confidence": 0.96, "situation": "Conference" },
        { "text": "수익률 곡선 역전", "language": "ko", "alias_type": "TRANSLATION", "confidence": 0.92, "situation": "Technical Meeting" }
      ],
      "contextual_terms": [
        {
          "domain": "Finance",
          "situation": "Conference",
          "language": "ko",
          "expression": "장단기 금리 역전",
          "register": "formal",
          "confidence": 0.96,
          "note": "국내 언론·애널리스트 브리핑에서 가장 자연스러운 표현"
        }
      ],
      "examples": [
        {
          "language": "en",
          "text": "The 2s10s yield curve inversion persisted for several quarters.",
          "translation": "2년물과 10년물 국채의 장단기 금리 역전이 수 분기 동안 이어졌습니다.",
          "situation": "Conference"
        }
      ]
    }
  ],
  "relations": [
    {
      "source_key": "yield_curve_inversion",
      "relation_type": "RELATED_TO",
      "target_key": "recession_indicator",
      "confidence": 0.9,
      "note": "경기 침체 선행 지표로 자주 함께 논의됨"
    }
  ]
}
```

---

## 허용 열거값

- **`node_type`**: `CONCEPT`, `TECHNOLOGY`, `TERM`, `ACRONYM`, `ENTITY`, `ORGANIZATION`, `PRODUCT`, `EVENT`, `PHRASE`, `PROCESS`, `METHOD`, `COMPONENT`
- **`alias_type`**: `CANONICAL`, `ACRONYM`, `SYNONYM`, `TRANSLATION`, `ABBREVIATION`, `VARIANT`
- **`relation_type`**: `IS_A`, `PART_OF`, `RELATED_TO`, `DEPENDS_ON`, `USED_FOR`, `ABBREVIATION_OF`, `TRANSLATED_AS`, `CONTRASTS_WITH`, `APPLIES_IN`, `CAUSES`
- **`source_type`**: `LocalKnowledgePack`, `OfficialDocument`, `Dictionary`, `Glossary`, `AcademicPublication`, `UserDocument`
- **`verification_status`**: `Verified`, `SourceDerived`, `Inferred`, `Unverified`
- **다의어 작성 규칙**: 같은 영문/국문 표기라도 도메인이나 법적·기술적 의미가 다르면 반드시 별도의 `concepts` 항목(예: `alignment_ai` vs `alignment_business`, `legal_001_피고인` vs `legal_002_피고`)으로 분리하고 `CONTRASTS_WITH` 관계를 추가하세요.
