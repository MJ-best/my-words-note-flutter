import Foundation

/// Supported interpreter working languages available in built-in & external Knowledge Packs.
enum InterpreterLanguage: String, CaseIterable, Identifiable, Hashable {
    case ko = "ko"
    case en = "en"
    case ru = "ru"
    case ja = "ja"

    var id: String { rawValue }

    var codeBadge: String { rawValue.uppercased() }

    var displayName: String {
        switch self {
        case .ko: return "한국어"
        case .en: return "English"
        case .ru: return "Русский"
        case .ja: return "日本語"
        }
    }

    var shortKoreanName: String {
        switch self {
        case .ko: return "한"
        case .en: return "영"
        case .ru: return "러"
        case .ja: return "일"
        }
    }

    static var defaultCodes: Set<String> {
        Set(allCases.map(\.rawValue))
    }
}

/// Primary interpreting domain groups mapped to canonical Knowledge Pack `primary_domain` values.
enum InterpreterDomain: String, CaseIterable, Identifiable, Hashable {
    case medicine = "Medicine"
    case law = "Law"
    case networking = "Networking"
    case aiMl = "AI / ML"
    case business = "Business"

    var id: String { rawValue }

    var koreanTitle: String {
        switch self {
        case .medicine: return "의료"
        case .law: return "법률"
        case .networking: return "네트워킹 · IT"
        case .aiMl: return "AI / ML"
        case .business: return "비즈니스"
        }
    }

    var subtitle: String {
        switch self {
        case .medicine: return "Medicine · 진료·약물·임상"
        case .law: return "Law · 형사·민사·소송"
        case .networking: return "Networking · IT · 인프라"
        case .aiMl: return "AI / ML · 모델·정렬"
        case .business: return "Business · 경영·금융"
        }
    }

    var systemImage: String {
        switch self {
        case .medicine: return "cross.case"
        case .law: return "scale.3d"
        case .networking: return "network"
        case .aiMl: return "cpu"
        case .business: return "briefcase"
        }
    }

    /// Underlying `primary_domain` values grouped under this user-facing domain choice.
    var matchedPrimaryDomains: Set<String> {
        switch self {
        case .medicine:
            return ["medicine"]
        case .law:
            return ["law"]
        case .networking:
            return ["networking", "it", "cybersecurity", "engineering"]
        case .aiMl:
            return ["ai / ml"]
        case .business:
            return ["business", "finance", "general"]
        }
    }
}

struct DemoPromptItem: Identifiable, Hashable {
    let query: String
    let subtitle: String
    var id: String { query }
}

enum InterpreterProfileHelpers {
    static func orderedLanguages(from codes: Set<String>) -> [InterpreterLanguage] {
        let filtered = InterpreterLanguage.allCases.filter { codes.contains($0.rawValue) }
        return filtered.isEmpty ? InterpreterLanguage.allCases : filtered
    }

    static func orderedDomains(from rawValues: Set<String>) -> [InterpreterDomain] {
        InterpreterDomain.allCases.filter { rawValues.contains($0.rawValue) }
    }

    static func languageSummary(for codes: Set<String>) -> String {
        let langs = orderedLanguages(from: codes)
        if langs.count == InterpreterLanguage.allCases.count {
            return "한·영·러·일"
        }
        return langs.map(\.shortKoreanName).joined(separator: "·")
    }

    static func domainSummary(for rawValues: Set<String>) -> String {
        let domains = orderedDomains(from: rawValues)
        if domains.isEmpty || domains.count == InterpreterDomain.allCases.count {
            return "전체 분야"
        }
        return domains.map(\.koreanTitle).joined(separator: " · ")
    }

    static func matches(
        primaryDomain: String,
        secondaryDomains: [String] = [],
        selectedDomains: Set<String>
    ) -> Bool {
        if selectedDomains.isEmpty {
            return true
        }
        var allowedLower: Set<String> = []
        for raw in selectedDomains {
            if let mapped = InterpreterDomain(rawValue: raw) {
                allowedLower.formUnion(mapped.matchedPrimaryDomains)
            } else {
                allowedLower.insert(raw.lowercased())
            }
        }
        if allowedLower.contains(primaryDomain.lowercased()) {
            return true
        }
        return secondaryDomains.contains { allowedLower.contains($0.lowercased()) }
    }

    static func demoPrompts(
        for selectedDomains: Set<String>,
        languages: Set<String>
    ) -> [DemoPromptItem] {
        let hasRu = languages.contains("ru")
        let hasKo = languages.contains("ko")

        if selectedDomains.isEmpty {
            return [
                DemoPromptItem(query: hasKo ? "진통제" : "painkiller", subtitle: "의료 다국어"),
                DemoPromptItem(query: "defendant", subtitle: "법률 동음이의"),
                DemoPromptItem(query: "ECMP", subtitle: "IT 약어·그래프"),
                DemoPromptItem(query: "Alignment", subtitle: "4개 분야 분기"),
            ]
        }

        var items: [DemoPromptItem] = []
        let active = orderedDomains(from: selectedDomains)
        for domain in active {
            switch domain {
            case .medicine:
                items.append(DemoPromptItem(query: hasKo ? "진통제" : "painkiller", subtitle: "의료 기본"))
                if hasRu {
                    items.append(DemoPromptItem(query: "давление", subtitle: "러시아어 검색"))
                } else {
                    items.append(DemoPromptItem(query: hasKo ? "항생제" : "antibiotic", subtitle: "임상 약물"))
                }
            case .law:
                items.append(DemoPromptItem(query: "defendant", subtitle: "피고인 vs 피고"))
                if hasRu {
                    items.append(DemoPromptItem(query: "свидетель", subtitle: "러시아어 법률"))
                } else {
                    items.append(DemoPromptItem(query: hasKo ? "원고" : "plaintiff", subtitle: "소송 당사자"))
                }
            case .networking:
                items.append(DemoPromptItem(query: "ECMP", subtitle: "약어·관계 그래프"))
                items.append(DemoPromptItem(query: "RDMA", subtitle: "네트워크 기술"))
            case .aiMl:
                items.append(DemoPromptItem(query: "Alignment", subtitle: "AI 정렬 개념"))
            case .business:
                items.append(DemoPromptItem(query: "Alignment", subtitle: "비즈니스 정합성"))
            }
        }
        return Array(items.prefix(4))
    }
}
