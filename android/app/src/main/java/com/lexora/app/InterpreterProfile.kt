package com.lexora.app

import uniffi.lexora_ffi.FfiSearchHit
import uniffi.lexora_ffi.FfiTranslationCandidate

enum class InterpreterLanguage(
    val code: String,
    val codeBadge: String,
    val displayName: String,
    val shortKoreanName: String
) {
    KO("ko", "KO", "한국어", "한"),
    EN("en", "EN", "English", "영"),
    RU("ru", "RU", "Русский", "러"),
    JA("ja", "JA", "日本語", "일");

    companion object {
        val defaultCodes: Set<String> = entries.map { it.code }.toSet()
    }
}

enum class InterpreterDomain(
    val rawValue: String,
    val koreanTitle: String,
    val subtitle: String,
    val matchedPrimaryDomains: Set<String>
) {
    MEDICINE(
        rawValue = "Medicine",
        koreanTitle = "의료",
        subtitle = "Medicine · 진료·약물·임상",
        matchedPrimaryDomains = setOf("medicine")
    ),
    LAW(
        rawValue = "Law",
        koreanTitle = "법률",
        subtitle = "Law · 형사·민사·소송",
        matchedPrimaryDomains = setOf("law")
    ),
    NETWORKING(
        rawValue = "Networking",
        koreanTitle = "네트워킹 · IT",
        subtitle = "Networking · IT · 인프라",
        matchedPrimaryDomains = setOf("networking", "it", "cybersecurity", "engineering")
    ),
    AI_ML(
        rawValue = "AI / ML",
        koreanTitle = "AI / ML",
        subtitle = "AI / ML · 모델·정렬",
        matchedPrimaryDomains = setOf("ai / ml")
    ),
    BUSINESS(
        rawValue = "Business",
        koreanTitle = "비즈니스",
        subtitle = "Business · 경영·금융",
        matchedPrimaryDomains = setOf("business", "finance", "general")
    );

    companion object {
        fun fromRaw(raw: String): InterpreterDomain? =
            entries.firstOrNull { it.rawValue.equals(raw, ignoreCase = true) }
    }
}

data class DemoPromptItem(
    val query: String,
    val subtitle: String
)

object InterpreterProfileHelpers {
    const val ALL_DOMAINS_OVERRIDE = "__ALL__"

    fun orderedLanguages(codes: Set<String>): List<InterpreterLanguage> {
        val filtered = InterpreterLanguage.entries.filter { it.code in codes }
        return filtered.ifEmpty { InterpreterLanguage.entries }
    }

    fun orderedDomains(rawValues: Set<String>): List<InterpreterDomain> =
        InterpreterDomain.entries.filter { it.rawValue in rawValues }

    fun languageSummary(codes: Set<String>): String {
        val langs = orderedLanguages(codes)
        if (langs.size == InterpreterLanguage.entries.size) {
            return "한·영·러·일"
        }
        return langs.joinToString("·") { it.shortKoreanName }
    }

    fun domainSummary(rawValues: Set<String>): String {
        val domains = orderedDomains(rawValues)
        if (domains.isEmpty() || domains.size == InterpreterDomain.entries.size) {
            return "전체 분야"
        }
        return domains.joinToString(" · ") { it.koreanTitle }
    }

    fun matches(
        primaryDomain: String,
        secondaryDomains: List<String> = emptyList(),
        selectedDomains: Set<String>
    ): Boolean {
        if (selectedDomains.isEmpty()) return true
        val allowedLower = buildSet {
            for (raw in selectedDomains) {
                val mapped = InterpreterDomain.fromRaw(raw)
                if (mapped != null) {
                    addAll(mapped.matchedPrimaryDomains)
                } else {
                    add(raw.lowercase())
                }
            }
        }
        if (primaryDomain.lowercase() in allowedLower) return true
        return secondaryDomains.any { it.lowercase() in allowedLower }
    }

    fun filterTranslations(
        candidates: List<FfiTranslationCandidate>,
        selectedLanguages: Set<String>
    ): List<FfiTranslationCandidate> {
        val allowed = selectedLanguages.map { it.lowercase() }.toSet()
        val langOrder = InterpreterLanguage.entries.map { it.code }
        val matching = candidates.filter { it.language.lowercase() in allowed }
        val base = matching.ifEmpty { candidates }
        return base.sortedWith(
            compareByDescending<FfiTranslationCandidate> { it.isUserPreferred }
                .thenBy {
                    val idx = langOrder.indexOf(it.language.lowercase())
                    if (idx >= 0) idx else 99
                }
                .thenByDescending { it.confidence }
        )
    }

    fun displayTranslationsForCard(
        hit: FfiSearchHit,
        selectedLanguages: Set<String>
    ): List<FfiTranslationCandidate> {
        val ordered = filterTranslations(hit.topTranslations, selectedLanguages)
        val picked = mutableListOf<FfiTranslationCandidate>()
        val seen = mutableSetOf<String>()
        for (tr in ordered) {
            if (seen.add(tr.language.lowercase())) {
                picked.add(tr)
            }
            if (picked.size >= 3) break
        }
        return picked
    }

    fun demoPrompts(
        selectedDomains: Set<String>,
        languages: Set<String>
    ): List<DemoPromptItem> {
        val hasRu = "ru" in languages
        val hasKo = "ko" in languages

        if (selectedDomains.isEmpty()) {
            return listOf(
                DemoPromptItem(if (hasKo) "진통제" else "painkiller", "의료 다국어"),
                DemoPromptItem("defendant", "법률 동음이의"),
                DemoPromptItem("ECMP", "IT 약어·그래프"),
                DemoPromptItem("Alignment", "4개 분야 분기")
            )
        }

        val items = mutableListOf<DemoPromptItem>()
        for (domain in orderedDomains(selectedDomains)) {
            when (domain) {
                InterpreterDomain.MEDICINE -> {
                    items.add(DemoPromptItem(if (hasKo) "진통제" else "painkiller", "의료 기본"))
                    if (hasRu) {
                        items.add(DemoPromptItem("давление", "러시아어 검색"))
                    } else {
                        items.add(DemoPromptItem(if (hasKo) "항생제" else "antibiotic", "임상 약물"))
                    }
                }
                InterpreterDomain.LAW -> {
                    items.add(DemoPromptItem("defendant", "피고인 vs 피고"))
                    if (hasRu) {
                        items.add(DemoPromptItem("свидетель", "러시아어 법률"))
                    } else {
                        items.add(DemoPromptItem(if (hasKo) "원고" else "plaintiff", "소송 당사자"))
                    }
                }
                InterpreterDomain.NETWORKING -> {
                    items.add(DemoPromptItem("ECMP", "약어·관계 그래프"))
                    items.add(DemoPromptItem("RDMA", "네트워크 기술"))
                }
                InterpreterDomain.AI_ML -> {
                    items.add(DemoPromptItem("Alignment", "AI 정렬 개념"))
                }
                InterpreterDomain.BUSINESS -> {
                    items.add(DemoPromptItem("Alignment", "비즈니스 정합성"))
                }
            }
        }
        return items.take(4)
    }
}
