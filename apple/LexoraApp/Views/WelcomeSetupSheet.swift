import SwiftUI

/// First-launch & re-openable setup guide allowing interpreters to choose working languages
/// (e.g. Korean + Russian + English) and primary interpreting domains (Medicine, Law, IT, etc.).
struct WelcomeSetupSheet: View {
    @EnvironmentObject private var store: LexoraStore
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 20) {
                    headerBanner
                    quickGuideCard
                    languageSection
                    domainSection
                }
                .padding(.horizontal, 18)
                .padding(.vertical, 16)
            }
            .background(Color.lexoraSecondaryBackground)
            .navigationTitle("LEXORA 설정 · 가이드")
            .lexoraInlineTitle()
            .toolbar {
                if store.hasCompletedOnboarding {
                    ToolbarItem(placement: .cancellationAction) {
                        Button("닫기") {
                            store.showingSetupSheet = false
                            dismiss()
                        }
                    }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button(store.hasCompletedOnboarding ? "적용" : "시작하기") {
                        store.completeOnboarding()
                        dismiss()
                    }
                    .fontWeight(.semibold)
                }
            }
            .safeAreaInset(edge: .bottom) {
                VStack(spacing: 0) {
                    Divider()
                    Button {
                        store.completeOnboarding()
                        dismiss()
                    } label: {
                        HStack {
                            Spacer()
                            Text(store.hasCompletedOnboarding ? "선택한 언어·분야 적용하기" : "LEXORA 시작하기")
                                .font(.headline)
                            Spacer()
                        }
                        .padding(.vertical, 13)
                        .background(Color.accentColor)
                        .foregroundStyle(.white)
                        .clipShape(RoundedRectangle(cornerRadius: 12))
                    }
                    .buttonStyle(.plain)
                    .padding(.horizontal, 18)
                    .padding(.vertical, 12)
                    .background(Color.lexoraCardBackground)
                }
            }
        }
        #if os(macOS)
        .frame(minWidth: 520, minHeight: 620)
        #endif
    }

    private var headerBanner: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack(spacing: 8) {
                Image(systemName: "point.3.connected.trianglepath.dotted")
                    .font(.title3)
                    .foregroundStyle(Color.accentColor)
                Text("오프라인 통역 지식 어시스턴트")
                    .font(.headline)
            }
            Text("사용할 언어와 통역 분야를 고르면 첫 화면·검색·라이브러리·그래프가 내 통역 환경에 맞게 정리됩니다.")
                .font(.footnote)
                .foregroundStyle(.secondary)
        }
        .padding(14)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color.lexoraCardBackground)
        .clipShape(RoundedRectangle(cornerRadius: 14))
        .overlay(
            RoundedRectangle(cornerRadius: 14)
                .stroke(Color.lexoraHairlineBorder.opacity(0.6), lineWidth: 1)
        )
    }

    private var quickGuideCard: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("30초 사용 가이드")
                .font(.subheadline.weight(.semibold))

            guideRow(
                icon: "magnifyingglass",
                color: .blue,
                title: "1. 즉시 오프라인 검색",
                detail: "약어(ECMP), 원어(defendant), 한국어(진통제), 러시아어(давление) 모두 인터넷 없이 바로 검색됩니다."
            )
            guideRow(
                icon: "point.3.connected.trianglepath.dotted",
                color: .indigo,
                title: "2. 문맥 분기 & 개념 그래프",
                detail: "동음이의어는 분야별로 자동 분기되며, 개념 상세와 Library → Graph에서 연관 용어를 탐색합니다."
            )
            guideRow(
                icon: "star.fill",
                color: .orange,
                title: "3. 나만의 표현 고정 & PDF 분석",
                detail: "자주 쓰는 통역 표현에 ★ 즐겨찾기를 고정하고, Documents 탭에서 회의 PDF 용어를 로컬 추출합니다."
            )
        }
        .padding(14)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color.lexoraCardBackground)
        .clipShape(RoundedRectangle(cornerRadius: 14))
        .overlay(
            RoundedRectangle(cornerRadius: 14)
                .stroke(Color.lexoraHairlineBorder.opacity(0.6), lineWidth: 1)
        )
    }

    private func guideRow(icon: String, color: Color, title: String, detail: String) -> some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: icon)
                .font(.caption.weight(.semibold))
                .foregroundStyle(color)
                .frame(width: 24, height: 24)
                .background(color.opacity(0.12))
                .clipShape(RoundedRectangle(cornerRadius: 7))
            VStack(alignment: .leading, spacing: 2) {
                Text(title)
                    .font(.caption.weight(.semibold))
                Text(detail)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private var languageSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("1. 사용할 언어 선택")
                    .font(.subheadline.weight(.semibold))
                Spacer()
                Text(InterpreterProfileHelpers.languageSummary(for: store.selectedLanguages))
                    .font(.caption.weight(.medium))
                    .foregroundStyle(Color.accentColor)
            }

            // 1-tap presets for common interpreter language pairs
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    presetButton("한·러·영", codes: ["ko", "ru", "en"])
                    presetButton("한·영", codes: ["ko", "en"])
                    presetButton("한·일·영", codes: ["ko", "ja", "en"])
                    presetButton("전체 (4개)", codes: ["ko", "en", "ru", "ja"])
                }
            }

            LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 8) {
                ForEach(InterpreterLanguage.allCases) { lang in
                    let isOn = store.selectedLanguages.contains(lang.rawValue)
                    Button {
                        store.toggleLanguage(lang.rawValue)
                    } label: {
                        HStack(spacing: 8) {
                            Text(lang.codeBadge)
                                .font(.caption2.bold())
                                .padding(.horizontal, 6)
                                .padding(.vertical, 3)
                                .background(isOn ? Color.accentColor : Color.lexoraTertiaryFill)
                                .foregroundStyle(isOn ? Color.white : Color.secondary)
                                .clipShape(RoundedRectangle(cornerRadius: 5))
                            Text(lang.displayName)
                                .font(.subheadline.weight(.medium))
                                .foregroundStyle(.primary)
                            Spacer()
                            Image(systemName: isOn ? "checkmark.circle.fill" : "circle")
                                .foregroundStyle(isOn ? Color.accentColor : Color.secondary.opacity(0.5))
                        }
                        .padding(.horizontal, 11)
                        .padding(.vertical, 10)
                        .background(isOn ? Color.accentColor.opacity(0.08) : Color.lexoraCardBackground)
                        .clipShape(RoundedRectangle(cornerRadius: 10))
                        .overlay(
                            RoundedRectangle(cornerRadius: 10)
                                .stroke(isOn ? Color.accentColor : Color.lexoraHairlineBorder.opacity(0.7), lineWidth: isOn ? 1.3 : 1)
                        )
                    }
                    .buttonStyle(.plain)
                }
            }

            Text("선택한 언어의 대역어 위주로 검색 결과와 개념 상세가 표시됩니다. (최소 1개 이상)")
                .font(.caption2)
                .foregroundStyle(.secondary)
        }
        .padding(14)
        .background(Color.lexoraCardBackground)
        .clipShape(RoundedRectangle(cornerRadius: 14))
        .overlay(
            RoundedRectangle(cornerRadius: 14)
                .stroke(Color.lexoraHairlineBorder.opacity(0.6), lineWidth: 1)
        )
    }

    private func presetButton(_ title: String, codes: [String]) -> some View {
        let isMatch = store.selectedLanguages == Set(codes)
        return Button {
            store.applyLanguagePreset(codes)
        } label: {
            Text(title)
                .font(.caption.weight(.medium))
                .padding(.horizontal, 10)
                .padding(.vertical, 5)
                .background(isMatch ? Color.accentColor : Color.lexoraTertiaryFill)
                .foregroundStyle(isMatch ? Color.white : Color.primary)
                .clipShape(Capsule())
        }
        .buttonStyle(.plain)
    }

    private var domainSection: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("2. 통역 분야 선택")
                    .font(.subheadline.weight(.semibold))
                Spacer()
                Text(InterpreterProfileHelpers.domainSummary(for: store.selectedDomains))
                    .font(.caption.weight(.medium))
                    .foregroundStyle(Color.accentColor)
            }

            // "All domains" toggle row
            let isAllSelected = store.selectedDomains.isEmpty
            Button {
                store.selectAllDomains()
            } label: {
                HStack(spacing: 10) {
                    Image(systemName: "square.grid.2x2")
                        .foregroundStyle(isAllSelected ? Color.accentColor : Color.secondary)
                        .frame(width: 22)
                    VStack(alignment: .leading, spacing: 1) {
                        Text("전체 분야")
                            .font(.subheadline.weight(.semibold))
                            .foregroundStyle(.primary)
                        Text("의료·법률·IT·AI·비즈니스 모든 용어 표시")
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                    }
                    Spacer()
                    Image(systemName: isAllSelected ? "checkmark.circle.fill" : "circle")
                        .foregroundStyle(isAllSelected ? Color.accentColor : Color.secondary.opacity(0.5))
                }
                .padding(.horizontal, 12)
                .padding(.vertical, 10)
                .background(isAllSelected ? Color.accentColor.opacity(0.08) : Color.lexoraSecondaryBackground.opacity(0.5))
                .clipShape(RoundedRectangle(cornerRadius: 10))
                .overlay(
                    RoundedRectangle(cornerRadius: 10)
                        .stroke(isAllSelected ? Color.accentColor : Color.lexoraHairlineBorder.opacity(0.6), lineWidth: isAllSelected ? 1.3 : 1)
                )
            }
            .buttonStyle(.plain)

            VStack(spacing: 8) {
                ForEach(InterpreterDomain.allCases) { domain in
                    let isOn = store.selectedDomains.contains(domain.rawValue)
                    let count = store.conceptCount(for: domain)
                    Button {
                        store.togglePreferredDomain(domain.rawValue)
                    } label: {
                        HStack(spacing: 10) {
                            Image(systemName: domain.systemImage)
                                .foregroundStyle(isOn ? Color.accentColor : Color.secondary)
                                .frame(width: 22)
                            VStack(alignment: .leading, spacing: 1) {
                                Text(domain.koreanTitle)
                                    .font(.subheadline.weight(.medium))
                                    .foregroundStyle(.primary)
                                Text(domain.subtitle)
                                    .font(.caption2)
                                    .foregroundStyle(.secondary)
                            }
                            Spacer()
                            if count > 0 {
                                Text("\(count)")
                                    .font(.caption2.monospacedDigit())
                                    .foregroundStyle(.secondary)
                                    .padding(.horizontal, 6)
                                    .padding(.vertical, 2)
                                    .background(Color.lexoraTertiaryFill)
                                    .clipShape(Capsule())
                            }
                            Image(systemName: isOn ? "checkmark.circle.fill" : "circle")
                                .foregroundStyle(isOn ? Color.accentColor : Color.secondary.opacity(0.5))
                        }
                        .padding(.horizontal, 12)
                        .padding(.vertical, 10)
                        .background(isOn ? Color.accentColor.opacity(0.08) : Color.lexoraSecondaryBackground.opacity(0.5))
                        .clipShape(RoundedRectangle(cornerRadius: 10))
                        .overlay(
                            RoundedRectangle(cornerRadius: 10)
                                .stroke(isOn ? Color.accentColor : Color.lexoraHairlineBorder.opacity(0.6), lineWidth: isOn ? 1.3 : 1)
                        )
                    }
                    .buttonStyle(.plain)
                }
            }

            Text("복수 선택 가능 (예: 의료 + 법률). 선택을 모두 해제하면 전체 분야가 표시됩니다.")
                .font(.caption2)
                .foregroundStyle(.secondary)
        }
        .padding(14)
        .background(Color.lexoraCardBackground)
        .clipShape(RoundedRectangle(cornerRadius: 14))
        .overlay(
            RoundedRectangle(cornerRadius: 14)
                .stroke(Color.lexoraHairlineBorder.opacity(0.6), lineWidth: 1)
        )
    }
}
