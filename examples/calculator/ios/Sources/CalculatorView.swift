import Appd
import SwiftUI

/// The one screen: upright the display over the keys, with what is remembered a tap away; turned, both side by side
/// and one more column of keys.
struct CalculatorView: View {
    let screen: Screen
    @State private var remembers = false

    private func piece(_ name: String) -> JSON { screen.panels.first { $0.name == name }?.pieces.first?[name] ?? .null }

    var body: some View {
        GeometryReader { room in
            let turned = room.size.width > room.size.height
            Group {
                if screen.panels.isEmpty {
                    FirstView()
                } else if turned {
                    HStack(spacing: 20) {
                        HistoryView(entries: entries, press: press("history"))
                            .frame(width: room.size.width * 0.32)
                            .clipShape(.rect(cornerRadius: 24))
                        VStack(spacing: 6) { display(turned: true); keypad(turned: true) }
                    }
                    // (A phone with a home button has no margin of its own on its side.)
                    .padding(8)
                } else {
                    VStack(spacing: 12) {
                        HStack {
                            Button { remembers = true } label: { Image(systemName: "clock.arrow.circlepath").font(.title3.weight(.medium)).frame(width: 44, height: 44) }
                                .accessibilityLabel("History")
                            Spacer()
                        }
                        Spacer(minLength: 0)
                        display(turned: false)
                        keypad(turned: false)
                    }
                    .padding(.horizontal, 16)
                    .padding(.bottom, 8)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .background(Color(.systemBackground))
        .tint(.orange)
        .sheet(isPresented: $remembers) {
            NavigationStack {
                HistoryView(entries: entries, press: press("history")) { remembers = false }
                    .navigationTitle("History")
                    .navigationBarTitleDisplayMode(.inline)
                    .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { remembers = false } } }
            }
            .presentationDetents([.medium, .large])
        }
        .task { await screen.show() }
    }

    private var entries: JSON { piece("history") }
    private func display(turned: Bool) -> some View { DisplayView(shown: Shown(piece("display")), turned: turned) }
    private func keypad(turned: Bool) -> some View {
        KeypadView(rows: piece("keypad")[turned ? "turned" : "upright"].list.map { $0.list.map(Key.init) }, turned: turned, press: press("keypad"))
    }

    /// Asked how each key is doing, everything would be drawn again for each of them; a key only has to be pressed.
    private func press(_ panel: String) -> (JSON) -> Void {
        { action in screen.panels.first { $0.name == panel }?.action(action).press() }
    }
}

/// What there is before the keys are here, which is once: the app fetches them when it is opened for the first time. It goes on by itself.
/// (With a connection that takes a moment, and nobody has to read anything for that long.)
struct FirstView: View {
    @State private var waits = false

    var body: some View {
        VStack(spacing: 16) {
            ProgressView().controlSize(.large)
            Text("Getting your calculator").font(.title2.weight(.semibold)).padding(.top, 8)
            Text("The first time, this needs a connection. After that, it works without one.")
                .font(.body).foregroundStyle(.secondary).multilineTextAlignment(.center).frame(maxWidth: 300)
        }
        .padding(24)
        .accessibilityElement(children: .combine)
        .opacity(waits ? 1 : 0)
        .animation(.easeIn(duration: 0.3), value: waits)
        .task { try? await Task.sleep(for: .seconds(1)); waits = !Task.isCancelled }
    }
}

/// What is typed, and what comes of it.
struct DisplayView: View {
    let shown: Shown
    let turned: Bool

    private var typed: String { shown.typed.isEmpty ? Words.number("0") : Words.sum(shown.typed) }
    private var below: String {
        if let wrong = shown.wrong { return Words.wrong(wrong) }
        return shown.result.map { (shown.exact ? "= " : "≈ ") + Words.number($0) } ?? ""
    }
    private var above: String { shown.of.isEmpty ? "" : Words.sum(shown.of) + (shown.exact ? " =" : " ≈") }

    var body: some View {
        VStack(alignment: .trailing, spacing: 2) {
            if !turned { Text(above.isEmpty ? " " : above).font(.title3).foregroundStyle(.secondary).lineLimit(1).truncationMode(.head) }
            Text(typed)
                .font(.system(size: turned ? 40 : 72, weight: .light, design: .rounded))
                .lineLimit(turned ? 1 : 2)
                .minimumScaleFactor(0.35)
                .multilineTextAlignment(.trailing)
                .contentTransition(.identity)
            Text(below.isEmpty ? " " : below)
                .font(turned ? .body : .title2)
                .foregroundStyle(shown.wrong == nil ? AnyShapeStyle(.secondary) : AnyShapeStyle(.red))
                .lineLimit(1)
                .minimumScaleFactor(0.5)
        }
        .monospacedDigit()
        .frame(maxWidth: .infinity, alignment: .trailing)
        .padding(.horizontal, 8)
        .contentShape(.rect)
        .contextMenu {
            if let number = shown.result ?? shown.typed.last?.number { Button("Copy", systemImage: "doc.on.doc") { UIPasteboard.general.string = Words.number(number) } }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(shown.typed.isEmpty ? Words.number("0") : Words.aloud(shown.typed))
        .accessibilityValue(shown.wrong.map(Words.wrong) ?? shown.result.map { "\(Words.aloud("=")) \(Words.number($0))" } ?? "")
        .accessibilityAddTraits(.updatesFrequently)
        .onChange(of: shown) { before, now in
            // A result that has just been asked for is said, and so is what is wrong.
            if let wrong = now.wrong, before.wrong == nil { AccessibilityNotification.Announcement(Words.wrong(wrong)).post() }
            else if !now.of.isEmpty, before.of.isEmpty { AccessibilityNotification.Announcement("\(Words.aloud("=")) \(Words.aloud(now.typed))").post() }
        }
    }
}

/// The keys, in as many rows as there are.
struct KeypadView: View {
    let rows: [[Key]]
    let turned: Bool
    let press: (JSON) -> Void
    /// How wide a round key is, which goes by how high the phone is as well: a lower one is as wide.
    @State private var side: CGFloat?

    var body: some View {
        let gap: CGFloat = turned ? 8 : 12
        Grid(horizontalSpacing: gap, verticalSpacing: gap) {
            // (A row is known by its keys: where another comes in above, the others move and stay who they are.)
            ForEach(rows, id: \.first?.id) { row in
                GridRow {
                    ForEach(row) { key in
                        let low = !turned && key.kind == .more
                        KeyView(key: key, turned: turned, low: low) { press(key.action) }
                            .frame(maxWidth: low ? side : nil)
                            .onGeometryChange(for: CGFloat.self) { $0.size.width.rounded() } action: { if !turned, !low { side = $0 } }
                            .frame(maxWidth: .infinity)
                            .transition(.move(edge: .bottom).combined(with: .opacity))
                    }
                }
            }
        }
        .animation(.spring(duration: 0.45), value: rows.map(\.count))
    }
}

struct KeyView: View {
    let key: Key
    let turned: Bool
    let low: Bool
    let press: () -> Void
    @State private var pressed = 0

    var body: some View {
        Button {
            pressed += 1
            press()
        } label: {
            // Round, or as wide and as high as there is room for. One that there is only besides is lower.
            if turned { face.frame(maxWidth: .infinity, maxHeight: .infinity) } else { face.frame(maxWidth: .infinity, maxHeight: .infinity).aspectRatio(low ? 1.8 : 1, contentMode: .fit) }
        }
        .buttonStyle(KeyStyle(kind: key.kind, size: low ? 22 : 30))
        .keyboardShortcut(shortcut)
        .sensoryFeedback(key.kind == .equals ? .impact(weight: .medium) : .impact(weight: .light), trigger: pressed)
        .accessibilityLabel(Words.aloud(key.id))
        .accessibilityAddTraits(.isKeyboardKey)
    }

    @ViewBuilder private var face: some View {
        switch key.id {
        case "⌫": Image(systemName: "delete.left")
        case "±": Image(systemName: "plus.forwardslash.minus")
        case "%": Image(systemName: "percent")
        case "÷": Image(systemName: "divide")
        case "×": Image(systemName: "multiply")
        case "−": Image(systemName: "minus")
        case "+": Image(systemName: "plus")
        case "=": Image(systemName: "equal")
        case ".": Text(Words.point)
        case "²", "³", "⁻¹": Text("x\(key.id)").italic()
        default: Text(key.kind == .digit ? Words.digit(Character(key.id)) : key.id)
        }
    }

    /// The same keys on a keyboard, where there is one.
    private var shortcut: KeyboardShortcut? {
        switch key.id {
        case "=": .init(.return, modifiers: [])
        case "⌫": .init(.delete, modifiers: [])
        case "C": .init(.escape, modifiers: [])
        case "×": .init("*", modifiers: [])
        case "÷": .init("/", modifiers: [])
        case "−": .init("-", modifiers: [])
        case "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "+", "%", "(", ")", ".": .init(KeyEquivalent(Character(key.id)), modifiers: [])
        default: nil
        }
    }
}

struct KeyStyle: ButtonStyle {
    let kind: Key.Kind
    let size: CGFloat

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.system(size: size, weight: .medium, design: .rounded))
            .minimumScaleFactor(0.6)
            .foregroundStyle(kind == .sign || kind == .equals ? .white : .primary)
            .background(fill, in: .capsule)
            .overlay { Capsule().fill(.white.opacity(configuration.isPressed ? 0.35 : 0)) }
            .scaleEffect(configuration.isPressed ? 0.95 : 1)
            // Down at once, and up again in a moment.
            .animation(configuration.isPressed ? nil : .easeOut(duration: 0.18), value: configuration.isPressed)
    }

    private var fill: Color {
        switch kind {
        case .digit: Color(.secondarySystemFill)
        case .sign, .equals: .orange
        case .edit, .more: Color(.systemFill)
        }
    }
}

/// What came of the sums before, the newest first.
struct HistoryView: View {
    let entries: [Entry]
    let forget: JSON
    let press: (JSON) -> Void
    let used: () -> Void
    @State private var asks = false

    init(entries said: JSON, press: @escaping (JSON) -> Void, used: @escaping () -> Void = {}) {
        entries = said["entries"].list.map(Entry.init)
        forget = said["forget"]
        self.press = press
        self.used = used
    }

    var body: some View {
        if entries.isEmpty {
            ContentUnavailableView("Nothing yet", systemImage: "clock", description: Text("What you work out is kept here, on this phone only."))
                .background(Color(.secondarySystemBackground))
        } else {
            List {
                ForEach(entries) { entry in
                    Button { press(entry.use); used() } label: {
                        VStack(alignment: .trailing, spacing: 2) {
                            Text(Words.sum(entry.typed)).font(.subheadline).foregroundStyle(.secondary).lineLimit(2).multilineTextAlignment(.trailing)
                            Text((entry.exact ? "= " : "≈ ") + Words.number(entry.result)).font(.title3.weight(.medium)).foregroundStyle(Color.primary).lineLimit(1).minimumScaleFactor(0.5)
                        }
                        .monospacedDigit()
                        .frame(maxWidth: .infinity, alignment: .trailing)
                    }
                    .listRowBackground(Color.clear)
                    .alignmentGuide(.listRowSeparatorLeading) { _ in 0 }
                    .accessibilityLabel("\(Words.aloud(entry.typed)) \(Words.aloud("=")) \(Words.number(entry.result))")
                    .accessibilityHint("Puts the result into the calculation")
                    .contextMenu { Button("Copy", systemImage: "doc.on.doc") { UIPasteboard.general.string = Words.number(entry.result) } }
                    .swipeActions { Button("Delete", systemImage: "trash", role: .destructive) { press(entry.forget) } }
                }
                Button("Clear history", role: .destructive) { asks = true }
                    .frame(maxWidth: .infinity)
                    .listRowBackground(Color.clear)
                    .confirmationDialog("Clear history?", isPresented: $asks, titleVisibility: .visible) { Button("Clear history", role: .destructive) { press(forget) } }
            }
            .listStyle(.plain)
            .scrollContentBackground(.hidden)
            .background(Color(.secondarySystemBackground))
        }
    }
}
