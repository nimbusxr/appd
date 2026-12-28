import SwiftUI

/// Many below each other, of which those are there that are near. What stays at the upper edge (`sticky`) is there too when somebody has
/// scrolled past it: SwiftUI lets go of what is in a lazy stack, so it is in none.
struct Many<Rows: View>: View {
    let all: [Block], gap: Double
    /// What comes after the last of them, once somebody is near.
    var end: AnyView?
    @ViewBuilder let rows: ([Block]) -> Rows

    var body: some View {
        if all.contains(where: \.sticky) {
            let stretches = stretches
            VStack(alignment: .leading, spacing: gap) {
                ForEach(stretches.indices, id: \.self) { at in
                    if stretches[at].first?.sticky == true { rows(stretches[at]) } else { LazyVStack(alignment: .leading, spacing: gap) { rows(stretches[at]); if at == stretches.count - 1 { end } } }
                }
            }
        } else { LazyVStack(alignment: .leading, spacing: gap) { rows(all); end } }
    }
    /// Each that stays by itself, and all that is between two of those. The last has the end.
    private var stretches: [[Block]] {
        var stretches: [[Block]] = []
        for one in all { if one.sticky || stretches.last?.first?.sticky != false { stretches.append([one]) } else { stretches[stretches.count - 1].append(one) } }
        return end != nil && stretches.last?.first?.sticky == true ? stretches + [[]] : stretches
    }
}
