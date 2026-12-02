import SwiftUI

enum LexoraDestination: String, CaseIterable, Identifiable {
    case lookup = "Lookup"
    case library = "Library"
    case documents = "Documents"
    case settings = "Settings"

    var id: String { rawValue }

    var systemImage: String {
        switch self {
        case .lookup: return "magnifyingglass"
        case .library: return "books.vertical"
        case .documents: return "doc.text"
        case .settings: return "gearshape"
        }
    }
}

@main
struct LexoraApp: App {
    @StateObject private var store = LexoraStore()
    @State private var selection: LexoraDestination = .lookup

    var body: some Scene {
        WindowGroup {
            RootContainerView(selection: $selection)
                .environmentObject(store)
                #if os(macOS)
                .frame(minWidth: 820, minHeight: 560)
                #endif
        }
        #if os(macOS)
        .defaultSize(width: 1080, height: 740)
        .commands {
            CommandGroup(after: .textEditing) {
                Button("Focus Lookup Search") {
                    selection = .lookup
                    store.requestSearchFocus()
                }
                .keyboardShortcut("k", modifiers: [.command])
            }
            CommandGroup(replacing: .importExport) {
                Button("Import Meeting Document (PDF / TXT)...") {
                    selection = .documents
                    store.triggerDocumentImport()
                }
                .keyboardShortcut("i", modifiers: [.command])

                Button("Import Domain Knowledge Pack (.json)...") {
                    selection = .settings
                    store.triggerPackImport()
                }
                .keyboardShortcut("p", modifiers: [.command, .shift])

                Divider()

                Button("Export Local Backup...") {
                    selection = .settings
                    store.triggerBackupExport()
                }
                .keyboardShortcut("b", modifiers: [.command, .shift])
            }
        }
        #endif
    }
}

struct RootContainerView: View {
    @EnvironmentObject private var store: LexoraStore
    @Binding var selection: LexoraDestination

    var body: some View {
        Group {
            #if os(macOS)
            macOSSplitLayout
            #else
            iOSTabLayout
            #endif
        }
        .alert(
            "LEXORA",
            isPresented: Binding(
                get: { store.errorMessage != nil },
                set: { if !$0 { store.errorMessage = nil } }
            )
        ) {
            Button("OK", role: .cancel) {}
        } message: {
            Text(store.errorMessage ?? "")
        }
        .sheet(
            isPresented: Binding(
                get: { !store.hasCompletedOnboarding || store.showingSetupSheet },
                set: { presented in
                    if !presented {
                        if !store.hasCompletedOnboarding {
                            store.completeOnboarding()
                        } else {
                            store.showingSetupSheet = false
                        }
                    }
                }
            )
        ) {
            WelcomeSetupSheet()
                .environmentObject(store)
        }
    }

    #if os(macOS)
    private var macOSSplitLayout: some View {
        NavigationSplitView {
            List(LexoraDestination.allCases, selection: Binding(
                get: { Optional(selection) },
                set: { if let val = $0 { selection = val } }
            )) { dest in
                Label(dest.rawValue, systemImage: dest.systemImage)
                    .tag(dest)
            }
            .navigationTitle("LEXORA")
            .navigationSplitViewColumnWidth(min: 170, ideal: 200, max: 240)
        } detail: {
            destinationView(selection)
        }
    }
    #endif

    #if os(iOS)
    private var iOSTabLayout: some View {
        TabView(selection: $selection) {
            LookupView()
                .tabItem { Label("Lookup", systemImage: "magnifyingglass") }
                .tag(LexoraDestination.lookup)

            LibraryView()
                .tabItem { Label("Library", systemImage: "books.vertical") }
                .tag(LexoraDestination.library)

            DocumentsView()
                .tabItem { Label("Documents", systemImage: "doc.text") }
                .tag(LexoraDestination.documents)

            SettingsView()
                .tabItem { Label("Settings", systemImage: "gearshape") }
                .tag(LexoraDestination.settings)
        }
    }
    #endif

    @ViewBuilder
    private func destinationView(_ dest: LexoraDestination) -> some View {
        switch dest {
        case .lookup: LookupView()
        case .library: LibraryView()
        case .documents: DocumentsView()
        case .settings: SettingsView()
        }
    }
}
