package us.nimbusxr.appd.blocks

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.ParentDataModifier
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import us.nimbusxr.appd.AppdApp
import us.nimbusxr.appd.Screen
import us.nimbusxr.appd.get
import us.nimbusxr.appd.has
import kotlinx.serialization.json.JsonElement

/**
 * Draws a whole screen whose panels are made of blocks, with as much room between them and around them as whoever owns the screen
 * says. A panel may go to the edge all the same (`edge`), and one that has nothing to show takes no room.
 *
 *     Column(Modifier.verticalScroll(rememberScrollState()).safeDrawingPadding()) { BlockScreen(app.screen(place), app) }
 *
 * An app that draws other pieces besides goes through the panels itself, and finds the same in `gap`, `padding` and `panel.edge`.
 */
@Composable
fun BlockScreen(screen: Screen, app: AppdApp, modifier: Modifier = Modifier, theme: Theme? = null, pieces: Map<String, @Composable (Piece) -> Unit> = emptyMap()) {
    val now by screen.view.collectAsStateWithLifecycle(); val gap = (now.gap ?: 16.0).dp; val padding = (now.padding ?: 16.0).dp
    Layout({
        for (panel in now.panels) key(panel.id) {
            Column(AtEdge(panel.edge)) { for (piece in panel.pieces) if (piece.has("blocks")) Blocks(piece["blocks"], panel, app, theme = theme, pieces = pieces) }
        }
    }, modifier) { panels, room ->
        val edge = panels.map { it.parentData == true }; val by = padding.roundToPx()
        val all = panels.mapIndexed { at, one -> one.measure(Constraints.fixedWidth((room.maxWidth - if (edge[at]) 0 else 2 * by).coerceAtLeast(0))) }
        // What has nothing to show has no height.
        val shown = all.indices.filter { all[it].height > 0 }; val at = IntArray(all.size)
        var y = 0
        for ((which, one) in shown.withIndex()) { y += if (which > 0) gap.roundToPx() else if (edge[one]) 0 else by; at[one] = y; y += all[one].height }
        if (shown.isNotEmpty() && !edge[shown.last()]) y += by
        layout(room.maxWidth, y) { all.forEachIndexed { which, one -> one.placeRelative(if (edge[which]) 0 else by, at[which]) } }
    }
}

/** It goes to the sides; as the first one to the top as well, and as the last one to the bottom. */
private data class AtEdge(val edge: Boolean) : ParentDataModifier { override fun Density.modifyParentData(parentData: Any?) = edge }
