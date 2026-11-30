import SwiftUI
import UniformTypeIdentifiers

struct DocumentsView: View {
    @EnvironmentObject private var store: LexoraStore
    @State private var showingImporter = false

    var body: some View {
        NavigationStack {
            List {
                if let banner = store.statusBanner {
                    Section {
                        Text(banner)
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                    }
                }

                if store.documents.isEmpty {
                    ContentUnavailableView(
                        "No Meeting Documents",
                        systemImage: "doc.badge.plus",
                        description: Text("Import a PDF or briefing note. LEXORA extracts acronyms, terminology, and definitions completely offline.")
                    )
                } else {
                    Section("Imported Documents") {
                        ForEach(store.documents, id: \.id) { doc in
                            HStack(alignment: .top) {
                                VStack(alignment: .leading, spacing: 4) {
                                    HStack {
                                        Text(doc.title)
                                            .font(.headline)
                                        Spacer()
                                        Text(doc.status)
                                            .font(.caption2.weight(.semibold))
                                            .foregroundStyle(doc.status == "completed" ? .green : .orange)
                                    }
                                    Text("\(doc.fileName) · \(doc.pageCount) pages · \(doc.extractedTermCount) terms extracted")
                                        .font(.caption)
                                        .foregroundStyle(.secondary)
                                    if let err = doc.errorMessage {
                                        Text(err)
                                            .font(.caption)
                                            .foregroundStyle(.red)
                                    }
                                }
                                #if os(macOS)
                                Button(role: .destructive) {
                                    store.deleteDocument(id: doc.id)
                                } label: {
                                    Image(systemName: "trash")
                                }
                                .buttonStyle(.borderless)
                                .help("Delete document and prune doc-only concepts")
                                #endif
                            }
                            .padding(.vertical, 3)
                        }
                        .onDelete { indexSet in
                            for idx in indexSet {
                                store.deleteDocument(id: store.documents[idx].id)
                            }
                        }
                    }
                }
            }
            .lexoraInsetListStyle()
            .navigationTitle("Documents")
            .toolbar {
                ToolbarItem(placement: .primaryAction) {
                    Button {
                        showingImporter = true
                    } label: {
                        if store.isIngesting {
                            ProgressView()
                        } else {
                            Label("Import PDF", systemImage: "plus")
                        }
                    }
                    .disabled(store.isIngesting)
                }
            }
            .onChange(of: store.documentImportToken) { _, _ in
                showingImporter = true
            }
            .fileImporter(
                isPresented: $showingImporter,
                allowedContentTypes: [.pdf, .plainText],
                allowsMultipleSelection: false
            ) { result in
                if case .success(let urls) = result, let url = urls.first {
                    store.ingestPickedDocument(url: url)
                }
            }
        }
    }
}
