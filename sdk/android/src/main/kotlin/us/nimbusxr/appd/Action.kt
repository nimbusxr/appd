package us.nimbusxr.appd

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Job
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.serializer

// A press and what comes of it.

/**
 * A button of a component, and how it is doing: `panel.action(piece["lend"])`.
 *
 *     Button({ lend.press(mapOf("reader" to reader)) }, enabled = !lend.sending) { Text(lend.label) }
 *     lend.outcome?.fields?.get("reader")?.let { Text(it) }
 *
 * It is a value: another one each time something in it changes, and the same one otherwise. Like all of the SDK it is used
 * on the main thread.
 */
class Action internal constructor(
    /** As the component said them. `name` is what it is called aloud, where that is more than its label. */
    val label: String, val name: String?, val style: String?,
    /** Pressed, and there is no outcome yet: also while it waits for its turn. */
    val sending: Boolean,
    /**
     * From the press until the screen has caught up with it: it is being sent, or kept on this device, or done, and
     * the new screen is not there yet. What is being removed is hidden while this is true.
     */
    val underway: Boolean,
    /**
     * What came of the last press, also where one before it is answered later. Gone when it is pressed again, and when the
     * person has left the screen.
     */
    val outcome: Outcome?,
    internal val json: JsonElement, internal val panel: Panel?,
) {
    /** One for a preview or a test: it looks like this, and pressing it does nothing. */
    constructor(label: String, name: String? = null, style: String? = null, sending: Boolean = false, underway: Boolean = false, outcome: Outcome? = null) :
        this(label, name, style, sending, underway, outcome, JsonNull, null)

    /** Each press counts, as of a key: a view that lets nobody press a button while it is `sending` leaves this one. */
    val each: Boolean get() = json["each"].isTrue

    /** It only looks. What was typed for it is not used up by it: whoever empties inputs once something is done leaves them. */
    val looks: Boolean get() = onlyLooks(json["method"].text)

    /** The names of the inputs it asks for: which of a form are this button's. */
    val asks: List<String> get() = json["body"].asks

    /**
     * Does it. What is handed over goes into the request: where the component left a place for that name, there, and
     * else under its own name; what the component fixed stays as it said it. A value is whatever can be JSON.
     *
     * Presses are sent one after another, in the order they were made in. Pressed again before there is an outcome,
     * with the same values, it is still that one change and has that one's outcome; unless the component says that
     * each press counts, or something else was pressed at the same address since. Nobody has to wait for the outcome, and a
     * view that goes away stops nothing.
     *
     * One that only looks (`"method": "GET"`: more rows of a long list, or what fits a word) has its answer in the outcome. It
     * waits for no other and no other for it, nothing on the screens is asked for again after it, and it is given up when the
     * person leaves the screen. With `"QUERY"` it is the same, and what it asks is in no address: for what is long, or is not
     * to be written down on its way.
     */
    fun press(values: Map<String, Any?> = emptyMap()): Deferred<Outcome> = sent(JsonObject(values.mapValues { jsonOf(it.value) }))

    /** The same with a `@Serializable` type of the app's own: each of its properties is handed over by its name. */
    inline fun <reified T : Any> press(values: T): Deferred<Outcome> = sent(jsonOf(values, serializer<T>()))

    @PublishedApi internal fun sent(values: JsonElement): Deferred<Outcome> {
        if (panel == null) return CompletableDeferred(Outcome.Unreachable())
        return panel.screen.app.press(json, panel, values as? JsonObject ?: JsonObject(emptyMap()))
    }

    override fun equals(other: Any?) = other is Action && json == other.json && panel?.id == other.panel?.id && label == other.label && name == other.name &&
        style == other.style && sending == other.sending && underway == other.underway && outcome == other.outcome
    override fun hashCode() = json.hashCode()
    override fun toString() = "Action($label, sending=$sending, underway=$underway, outcome=$outcome)"
}

/** What came of a press. */
sealed interface Outcome {
    /** It is so. */
    data class Done(
        /** What the component answered. `answer.read<Loan>()` makes a type of the app's own of it. */
        val answer: JsonElement = JsonNull,
        /** The action's own words for it, if it has any: "Lent to Ada". */
        override val said: String? = null,
        /** Where it leads, if it leads somewhere. Whoever is still on the screen is taken there by `app.onGo`. */
        val go: Place? = null,
        /** This device did it by itself, and the origin has yet to agree. */
        override val change: Change? = null,
    ) : Outcome

    /** Nothing was done, and this is why. */
    data class Refused(
        /** The reason, in the component's words. */
        override val said: String? = null,
        /** The same as one word, if the component gave one, to go by: it says it to a person in another way tomorrow. */
        override val why: String? = null,
        /** What is wrong with an input, by its name. Empty where it is about none. */
        override val fields: Map<String, String> = emptyMap(),
        /** 400 to 499 where the component refused; 500 and above where it broke down over it. */
        val status: Int = 422,
    ) : Outcome {
        /**
         * What is still to be said of it where these inputs say what is wrong with them: nothing, its reason, or that and what is wrong
         * with the others. (Of one that is empty a component says `"name" is missing` to whoever asked, and "This is missing" at the input.)
         */
        internal fun left(inputs: Set<String>): String? {
            val words = said?.ifEmpty { null }
            fun covers(name: String, why: String) = words == why || (why.startsWith("This") && words == "\"$name\"" + why.drop(4))
            val others = fields.toSortedMap().filter { (name, why) -> name !in inputs && !covers(name, why) }.values
            val reason = if (fields.any { (name, why) -> name in inputs && covers(name, why) }) null else words
            return (listOfNotNull(reason) + others).joinToString(" ").ifEmpty { null }
        }
    }

    /** This device has written it down, and sends it as soon as there is a connection. */
    data class Kept(override val change: Change) : Outcome

    /**
     * Nobody answered: nobody knows whether it was done. Or appd says so itself, in `said`, where whatever did it died over it and a person
     * has to look. Pressed again it is still that one change, never a second one.
     */
    data class Unreachable(override val said: String? = null) : Outcome

    // Without asking which it is.
    val said: String? get() = null
    val why: String? get() = null
    val fields: Map<String, String> get() = emptyMap()
    val isDone: Boolean get() = this is Done
    /** What the origin has not heard of yet: it is kept here, or was done here alone. */
    val change: Change? get() = null
}

/** A change that the origin has not heard of yet. */
class Change internal constructor(val id: String, private val decided: suspend () -> Outcome) {
    /**
     * What the origin made of it, once it has: done or refused. It is watched for as long as somebody waits, also when the
     * person has left the screen. Unreachable where somebody signed out, or this device knows nothing of it any more.
     */
    suspend fun settled(): Outcome = decided()

    override fun equals(other: Any?) = other is Change && id == other.id
    override fun hashCode() = id.hashCode()
    override fun toString() = "Change($id)"
}

/** One press: what waits to be sent, or is being sent. */
internal class Press(val action: JsonElement, val body: JsonElement?, val doing: Doing, val panel: Panel, /** To which address outside it leads, if to one. */ val leads: Visit? = null, back: String = "") {
    val screen: Screen get() = panel.screen
    /** Which press of that button it is. */
    val number = doing.pressed()
    /** The person's visit to the screen that it was pressed on. */
    private val visit = screen.visit
    val outcome = CompletableDeferred<Outcome>()
    /** What is under way of one that only looks. */
    var looks: Job? = null
    /** The key it was sent with, from the first time; and whether it goes in a request of its own. */
    var key: String? = null
    var alone = false
    /** What says after a while that it takes a moment longer. */
    var late: Job? = null

    /** What its component is told of the address outside, for which `body` has a place; and whether they were there. */
    var came: JsonElement = jsonOf(mapOf("at" to back))
    var went = false
    /** What is sent. */
    val sends: JsonElement? get() = if (leads == null) body else (body ?: JsonNull).filled(mapOf(leads.came to came)) { jsonOf(mapOf("\$value" to it)) }

    /** The person is still where they pressed it. */
    val there get() = screen.stays && screen.visit == visit

    /** It ends with this, and no other screen comes of it. */
    fun end(what: Outcome) {
        doing.came(number, what, seen = true, there = there)
        outcome.complete(what)
    }

    /** It is not sent any more, or nobody wants to know. */
    fun giveUp() {
        looks?.cancel()
        end(Outcome.Unreachable())
    }
}

/** It was begun, and nobody knows how far it got: that is no refusal, and a second change beside it may do all of it twice. */
internal val JsonElement.isUnknown get() = this["error"]["code"].text == "HALF_DONE"

/** What an action's answer comes to. */
internal fun outcome(action: JsonElement, status: Int, answer: JsonElement, change: Change? = null): Outcome {
    val some = { text: String -> text.ifEmpty { null } }; val error = answer["error"]
    if (status !in 200..299) {
        if (answer.isUnknown) return Outcome.Unreachable(some(error["message"].text))
        // Two parts that one input filled: what is said of the first of them.
        val fields = (error["fields"] as? JsonObject).orEmpty().toSortedMap().entries.groupBy({ action["body"].input(it.key) }, { it.value.text }).mapValues { it.value.first() }
        return Outcome.Refused(some(error["message"].text), some(error["why"].text), fields, status)
    }
    return Outcome.Done(answer, some(answer.says(action["done"].text)), action["go"].place?.filled(answer), change)
}

/**
 * How an action is doing. Kept apart from the action, which its component sends anew with each screen: it is the same
 * one as long as it asks for the same and leads to the same, whatever it is called by then.
 */
internal class Doing(private val told: () -> Unit) {
    data class Key(val panel: String, val asks: JsonElement) {
        constructor(action: JsonElement, panel: Panel) : this(panel.id, (action as? JsonObject)?.let { JsonObject(it - setOf("label", "name", "style")) } ?: action)
    }
    data class Now(val sending: Boolean = false, val underway: Boolean = false, val outcome: Outcome? = null) {
        /** The button as it is then: the same one, for as long as nothing changes. */
        var button: Action? = null
    }
    var now = Now()
        private set

    /**
     * Its presses, by number: the last one, how many have no outcome yet, and those that this device keeps. And since which
     * read of the screen something of it is done, while none that was asked for later has come.
     */
    private var last = 0
    private var waiting = 0
    private val kept = mutableSetOf<Int>()
    private var since: Int? = null
    private var outcome: Outcome? = null

    /** It is pressed. Says which press of it this is. */
    fun pressed(): Int {
        last += 1
        waiting += 1
        outcome = null
        tell()
        return last
    }

    /**
     * What came of one press. The button shows it if it was the last: one made before that may be answered later. `seen`: the
     * screen shows it already. `there`: the person is still where the button is.
     */
    fun came(press: Int, what: Outcome, seen: Boolean, clock: Int = 0, there: Boolean) {
        waiting -= 1
        if (what is Outcome.Kept) kept += press
        comes(press, what, seen, clock, there || press in kept)
    }

    /** What became of one that was kept. */
    fun decided(press: Int, what: Outcome, clock: Int, there: Boolean) { if (kept.remove(press)) comes(press, what, false, clock, there) }

    private fun comes(press: Int, what: Outcome, seen: Boolean, clock: Int, there: Boolean) {
        if (what.isDone && !seen) since = clock
        if (press == last) outcome = what.takeIf { there }
        tell()
    }

    /** The screen as it was at that read is there. */
    fun caughtUp(read: Int) {
        if (read <= (since ?: return)) return
        since = null
        tell()
    }

    /** The person has left the screen. What is being sent or kept goes on. */
    fun left() {
        since = null
        if (outcome !is Outcome.Kept) outcome = null
        tell()
    }

    /** Somebody else is here now, or nobody. */
    fun forget() {
        kept.clear(); since = null; outcome = null
        tell()
    }

    private fun tell() {
        val next = Now(waiting > 0, waiting > 0 || kept.isNotEmpty() || since != null, outcome)
        if (next != now) { now = next; told() }
    }
}
