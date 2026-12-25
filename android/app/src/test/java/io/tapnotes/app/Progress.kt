package io.tapnotes.app

import uniffi.tapnotes_ffi.TheoryTopic

/** Progress as an exercise stores it: (stars, points) of each level, every page seen. */
fun storedProgress(level: Int, vararg levels: Pair<Int, Int>): String {
    val each = levels.joinToString(",") { (stars, points) ->
        """{"points":$points,"stars":$stars,"answers":$points,"ms":0.0}"""
    }
    return """{"level":$level,"levels":[$each],"seen":[${levels.joinToString(",") { "true" }}]}"""
}

/** `count` levels passed. */
fun passed(count: Int) = storedProgress(0, *Array(count) { 1 to 0 })

/** The last of `count` levels needs one right answer, the others are passed. */
fun almost(count: Int) = storedProgress(count - 1, *Array(count - 1) { 1 to 0 }, 0 to 19)

/** The lessons as the menu lists them for both hands. */
fun AppState.lessons() = shelf.rows(null, stored())

/** The first `count` lessons of the list are passed, slowly. */
fun AppState.passLessons(count: Int) = lessons().take(count).forEach { shelf.pass(it.name, null, 40u) }

/** Everything on the Path is passed. */
fun AppState.passAll() {
    passLessons(32)
    saveReading(passed(8))
    TheoryTopic.entries.forEach { saveTheory(it, passed(7)) }
    saveEar(passed(10))
}
