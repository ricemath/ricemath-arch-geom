package com.ricemath.archgeom.kotlin

import java.io.File
import kotlin.system.exitProcess

/** The failures that the checks of one run found. */
private val failures = mutableListOf<String>()

private fun check(ok: Boolean, message: String) {
    if (!ok) failures.add(message)
}

private fun finish(name: String) {
    if (failures.isNotEmpty()) {
        failures.take(50).forEach { System.err.println("FAIL: $it") }
        throw IllegalStateException("$name: ${failures.size} failure(s)")
    }
    println("$name: ok")
}

private fun camel(snake: String): String {
    val words = snake.split("_")
    return words[0] + words.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

// ---- coverage: every C function has a call in the wrapper or a line in the reasons file ----

private class Wrapper(val name: String, val types: List<String>)

private fun wrapperFunctions(): List<Wrapper> {
    val text = File("kotlin/src/main/kotlin/com/ricemath/archgeom/kotlin/Functions.kt").readText()
    return Regex("(?m)^fun (\\w+)\\((.*)\\): \\S+ =$").findAll(text).map { m ->
        val types = m.groupValues[2].split(", ").filter { it.isNotBlank() }
            .map { it.substringAfter(": ") }
        Wrapper(m.groupValues[1], types)
    }.toList()
}

private fun headerNames(): List<String> {
    val names = mutableListOf<String>()
    for (header in listOf("capi/include/ricemath_archgeom.h", "capi/include/ricemath_arch_geom_uncertain.h")) {
        val text = File(header).readText()
        Regex("(?m)^(?:int32_t|const char \\*)\\s*(rm_arch_?geom_\\w+)\\(").findAll(text)
            .forEach { names.add(it.groupValues[1]) }
    }
    return names
}

private fun hasCall(name: String, wrappers: List<Wrapper>): Boolean {
    var rest = name.replace(Regex("^rm_arch_?geom_"), "")
    val uncertain = rest.endsWith("_u")
    rest = rest.removeSuffix("_u")
    val single = rest.endsWith("_f32")
    rest = rest.removeSuffix("_f32")
    val propagate = rest.endsWith("_propagate")
    rest = rest.removeSuffix("_propagate")
    val wanted = (if (rest == "version") "libraryVersion" else camel(rest)) + (if (propagate) "Propagate" else "")
    val found = wrappers.filter { it.name == wanted }
    val types = found.flatMap { it.types }
    return when {
        rest == "version" -> found.isNotEmpty()
        (uncertain || propagate) && single -> false
        propagate -> found.isNotEmpty()
        uncertain -> types.any { it.startsWith("Measured") }
        single -> types.any { it.contains("Float") }
        else -> types.any { it.contains("Double") }
    }
}

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "the C headers have no function")
    val reasons = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }
        .associate { it.substringBefore('\t') to it.substringAfter('\t', "") }
    val wrappers = wrapperFunctions()
    check(wrappers.isNotEmpty(), "the wrapper has no function")
    for (name in names) {
        if (hasCall(name, wrappers)) continue
        val reason = reasons[name]
        check(reason != null && reason.isNotBlank(), "$name has no call in the wrapper and no line in not-in-this-package.tsv")
    }
    for (name in reasons.keys) {
        check(name in names, "not-in-this-package.tsv names $name, which is not in the C headers")
        check(!hasCall(name, wrappers), "$name has a call and a line in not-in-this-package.tsv")
    }
    finish("coverage")
}

// ---- replay of the case files that the Java replay uses ----

private val rows = mutableMapOf<String, Int>()

private fun num(text: String): Double = when (val lower = text.lowercase()) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> lower.toDouble()
}

private fun d(value: Double) = doubleArrayOf(value)

private fun d(value: Float) = doubleArrayOf(value.toDouble())

private fun f(a: DoubleArray, i: Int) = a[i].toFloat()

private fun floats(a: DoubleArray) = FloatArray(a.size) { a[it].toFloat() }

// A last unpaired coordinate is not a vertex.
private fun vertices(a: DoubleArray, from: Int) = a.copyOfRange(from, from + (a.size - from) / 2 * 2)

private fun limits(a: DoubleArray) = StairLimits(a[2], a[3], a[4], a[5], a[6], a[7])

private fun framing(list: FramingList): DoubleArray {
    val flat = list.toArray()
    return doubleArrayOf(list.groups().size.toDouble()) + flat
}

private fun call(name: String, a: DoubleArray, single: Boolean): DoubleArray = when (name) {
    "pitch_angle" -> if (single) d(pitchAngle(f(a, 0), f(a, 1))) else d(pitchAngle(a[0], a[1]))
    "pitch_from_angle" -> if (single) d(pitchFromAngle(f(a, 0))) else d(pitchFromAngle(a[0]))
    "slope_factor" -> if (single) d(slopeFactor(f(a, 0))) else d(slopeFactor(a[0]))
    "rafter_length" -> if (single) d(rafterLength(f(a, 0), f(a, 1))) else d(rafterLength(a[0], a[1]))
    "hip_valley" -> if (single) hipValley(f(a, 0), f(a, 1), f(a, 2)).toArray() else hipValley(a[0], a[1], a[2]).toArray()
    "roof_surface_area" -> if (single) d(roofSurfaceArea(f(a, 0), f(a, 1))) else d(roofSurfaceArea(a[0], a[1]))
    "gable_end_area" -> if (single) d(gableEndArea(f(a, 0), f(a, 1))) else d(gableEndArea(a[0], a[1]))
    "prismoidal_volume" -> if (single) d(prismoidalVolume(f(a, 0), f(a, 1), f(a, 2), f(a, 3))) else d(prismoidalVolume(a[0], a[1], a[2], a[3]))
    "average_end_area_volume" -> if (single) d(averageEndAreaVolume(f(a, 0), f(a, 1), f(a, 2))) else d(averageEndAreaVolume(a[0], a[1], a[2]))
    "frustum_volume" -> if (single) d(frustumVolume(f(a, 0), f(a, 1), f(a, 2))) else d(frustumVolume(a[0], a[1], a[2]))
    "cone_frustum_volume" -> if (single) d(coneFrustumVolume(f(a, 0), f(a, 1), f(a, 2))) else d(coneFrustumVolume(a[0], a[1], a[2]))
    "spherical_cap_volume" -> if (single) d(sphericalCapVolume(f(a, 0), f(a, 1))) else d(sphericalCapVolume(a[0], a[1]))
    "arc_from_chord_rise" -> if (single) arcFromChordRise(f(a, 0), f(a, 1)).toArray() else arcFromChordRise(a[0], a[1]).toArray()
    "arc_from_radius_angle" -> if (single) arcFromRadiusAngle(f(a, 0), f(a, 1)).toArray() else arcFromRadiusAngle(a[0], a[1]).toArray()
    "stair_layout" -> if (single) stairLayout(f(a, 0), f(a, 1), f(a, 2)).toArray() else stairLayout(a[0], a[1], a[2]).toArray()
    "stair_check" -> if (single) stairCheck(f(a, 0), f(a, 1), limits(a)).toArray() else stairCheck(a[0], a[1], limits(a)).toArray()
    "ramp_layout" -> if (single) rampLayout(f(a, 0), f(a, 1), f(a, 2), f(a, 3)).toArray() else rampLayout(a[0], a[1], a[2], a[3]).toArray()
    "ramp_check" -> if (single) rampCheck(f(a, 0), f(a, 1), f(a, 2), f(a, 3)).toArray() else rampCheck(a[0], a[1], a[2], a[3]).toArray()
    "polygon_props" -> if (single) polygonProps(floats(vertices(a, 0))).toArray() else polygonProps(vertices(a, 0)).toArray()
    "polygon_volume_under_plane" ->
        if (single) d(polygonVolumeUnderPlane(floats(vertices(a, 3)), f(a, 0), f(a, 1), f(a, 2)))
        else d(polygonVolumeUnderPlane(vertices(a, 3), a[0], a[1], a[2]))
    "shadow_angles" -> if (single) shadowAngles(f(a, 0), f(a, 1), f(a, 2)).toArray() else shadowAngles(a[0], a[1], a[2]).toArray()
    "overhang_shade" -> if (single) d(overhangShade(f(a, 0), f(a, 1), f(a, 2), f(a, 3))) else d(overhangShade(a[0], a[1], a[2], a[3]))
    "overhang_projection" -> if (single) d(overhangProjection(f(a, 0), f(a, 1), f(a, 2), f(a, 3))) else d(overhangProjection(a[0], a[1], a[2], a[3]))
    "fin_shade" -> if (single) d(finShade(f(a, 0), f(a, 1), f(a, 2), f(a, 3))) else d(finShade(a[0], a[1], a[2], a[3]))
    "winder_tread" -> if (single) winderTread(f(a, 0), f(a, 1), f(a, 2), f(a, 3)).toArray() else winderTread(a[0], a[1], a[2], a[3]).toArray()
    "flight_clear_height" -> if (single) flightClearHeight(f(a, 0), f(a, 1), f(a, 2), f(a, 3)).toArray() else flightClearHeight(a[0], a[1], a[2], a[3]).toArray()
    "winder_clear_height" -> if (single) d(winderClearHeight(f(a, 0), f(a, 1), f(a, 2), f(a, 3))) else d(winderClearHeight(a[0], a[1], a[2], a[3]))
    "headroom_opening_start" -> if (single) d(headroomOpeningStart(f(a, 0), f(a, 1), f(a, 2), f(a, 3))) else d(headroomOpeningStart(a[0], a[1], a[2], a[3]))
    "stair_landings" -> if (single) stairLandings(f(a, 0), f(a, 1), f(a, 2), f(a, 3), f(a, 4)).toArray() else stairLandings(a[0], a[1], a[2], a[3], a[4]).toArray()
    "rafter_cuts" -> if (single) rafterCuts(f(a, 0), f(a, 1)).toArray() else rafterCuts(a[0], a[1]).toArray()
    "hip_roof_framing" ->
        if (single) framing(hipRoofFraming(f(a, 0), f(a, 1), f(a, 2), f(a, 3)))
        else framing(hipRoofFraming(a[0], a[1], a[2], a[3]))
    "overhang_fins_shade" -> {
        val plate = FiniteOverhang(a[0], a[1], a[2], a[3])
        if (single) d(overhangFinsShade(plate, f(a, 4), f(a, 5), f(a, 6), f(a, 11), f(a, 12)) * f(a, 5) * f(a, 6))
        else d(overhangFinsShade(plate, a[4], a[5], a[6], a[11], a[12]) * a[5] * a[6])
    }
    "window_grid_shade" -> {
        val plate = FiniteOverhang(a[0], a[1], a[2], a[3])
        val grid = WindowGrid(a[5], a[6], a[7], a[8], a[9].toInt(), a[10].toInt())
        if (single) windowGridShade(plate, f(a, 4), grid, f(a, 11), f(a, 12)).toArray()
        else windowGridShade(plate, a[4], grid, a[11], a[12]).toArray()
    }
    else -> throw IllegalArgumentException("no Kotlin call for $name")
}

private fun replayFile(file: File, single: Boolean) {
    val eps = if (single) Math.ulp(1.0f).toDouble() else Math.ulp(1.0)
    var header = true
    for (line in file.readLines()) {
        if (line.startsWith("#") || line.isBlank()) continue
        if (header) {
            check(line == "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx", "columns of $file")
            header = false
            continue
        }
        val c = line.split("\t").toMutableList()
        if (c[1] != "-") continue
        val a = c[3].split(",").map { num(it) }.toDoubleArray()
        if (c[0] == "overhang_fins_shade") c[5] = c[5].replace("window_width", "width").replace("window_height", "height")
        val at = (if (single) "f32 " else "f64 ") + c[0] + " " + c[2]
        rows.merge(c[0] + (if (single) "/f32" else "/f64"), 1, Int::plus)
        try {
            val values = call(c[0], a, single)
            if (c[5] != "-") {
                check(false, "$at: want ${c[5]} got a result")
                continue
            }
            val y = values[c[4].toInt()]
            val o = num(c[6])
            val bound = num(c[8]) * eps * num(c[7])
            check(Math.abs(y - o) <= bound, "$at: got $y oracle $o bound $bound")
            if (c[9] != "-") {
                val x = num(c[9])
                check(Math.abs(y - x) <= bound + Math.abs(x - o), "$at: route x got $y x $x")
            }
        } catch (e: ArchGeomException) {
            if (c[5].startsWith("InvalidInput:")) {
                check(e.kind() == ErrorKind.INVALID_INPUT && e.field() == c[5].substring(13), "$at: want ${c[5]} got ${e.message}")
            } else {
                check(c[5] == "NotFinite" && e.kind() == ErrorKind.NOT_FINITE, "$at: want ${c[5]} got ${e.message}")
            }
        }
    }
}

private fun replay() {
    replayFile(File("tests/fixtures/cases.tsv"), false)
    replayFile(File("tests/fixtures/cases_f32.tsv"), true)
    for (name in listOf("stair_winder", "stair_headroom", "rust/rafter_cuts", "rust/framing", "rust/shade_window")) {
        replayFile(File("tests/data/$name.tsv"), false)
        replayFile(File("tests/data/${name}_f32.tsv"), true)
    }
    for (name in listOf("pitch_angle", "stair_check", "polygon_props", "shadow_angles", "hip_valley", "arc_from_chord_rise", "fin_shade")) {
        check((rows["$name/f64"] ?: 0) > 0, "no f64 rows of $name")
        check((rows["$name/f32"] ?: 0) > 0, "no f32 rows of $name")
    }
    val replayed = rows.keys.map { it.substringBefore('/') }.map { camel(it) }.toSet()
    for (w in wrapperFunctions().filter { it.types.any { t -> t.contains("Double") } && !it.name.endsWith("Propagate") }.map { it.name }.toSortedSet()) {
        if (w !in replayed) println("no replay data: $w (the case files have no row of this function; it is not a failure)")
    }
    finish("replay")
}

// ---- errors and the standard deviation ----

private fun fails(kind: ErrorKind, call: () -> Unit): Boolean = try {
    call()
    false
} catch (e: ArchGeomException) {
    e.kind() == kind
}

private fun errors() {
    check(Math.abs(rafterLength(run = 4.0, pitch = 0.75) - 5.0) <= 1e-12, "page example")
    try {
        rafterLength(run = 4.0, pitch = -1.0)
        check(false, "a negative pitch must throw")
    } catch (e: ArchGeomException) {
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind ${e.kind()}")
        check(e.field() == "pitch", "field ${e.field()}")
        check(e.argument() == 1, "argument ${e.argument()}")
        check(e.reason().isNotEmpty(), "reason")
    }
    check(fails(ErrorKind.INVALID_INPUT) { pitchAngle(Double.NaN, 1.0) }, "NaN must throw")
    check(Math.abs(rafterLength(4.0, 0.75) - 5.0) <= 1e-12, "call after an error")
    check(libraryVersion().isNotEmpty(), "version")
    val odd = try {
        polygonProps(doubleArrayOf(0.0, 0.0, 1.0))
        false
    } catch (e: IllegalArgumentException) {
        true
    }
    check(odd, "odd vertex array")
    val outer = doubleArrayOf(0.0, 0.0, 4.0, 0.0, 4.0, 4.0, 0.0, 4.0)
    val holes = arrayOf(doubleArrayOf(1.0, 1.0, 3.0, 1.0, 3.0, 3.0, 1.0, 3.0))
    check(Math.abs(polygonWithHolesProps(outer, holes).area() - 12.0) <= 1e-9, "area with a hole")
    val plain = rafterLength(run = measured(4.0, 0.1), pitch = measured(0.75))
    check(plain.isAvailable, "uncertain result")
    check(Math.abs(plain.value() - 5.0) <= 1e-12, "uncertain value")
    check(plain.stdDev() > 0.0, "standard deviation")
    check(fails(ErrorKind.INVALID_STD_DEV) { measured(1.0, -1.0) }, "negative standard deviation")
    val exact = measured(1.0)
    check(exact.stdDev() == 0.0, "default standard deviation")
    val two = rafterLengthPropagate(doubleArrayOf(4.0, 0.75), doubleArrayOf(0.1, 0.0))
    check(two.size() == 1, "propagate outputs")
    finish("errors")
}

// ---- the page ----

private fun page() {
    val text = File("kotlin/README.md").readText()
    check(!text.lines().contains("<!-- package: in preparation -->"), "the page says the package is in preparation")
    for (heading in listOf("## Install", "## Quick start", "## Errors", "## Functions", "## Release notes")) {
        check(text.lines().contains(heading), "the page has no $heading")
    }
    for (word in listOf("Maven Central", "Packagist", "NuGet", "Swift package index")) {
        check(!text.contains(word), "the page names $word")
    }
    val start = text.indexOf("<!-- functions:start -->")
    val end = text.indexOf("<!-- functions:end -->")
    check(start in 0 until end, "the page has no function table")
    val table = text.substring(start, end)
    val names = wrapperFunctions().map { it.name }.filter { !it.endsWith("Propagate") }.toSortedSet()
    for (name in names) check(table.contains("`$name("), "the table has no line of $name")
    check(names.isNotEmpty(), "no function")
    finish("page")
}

fun main(args: Array<String>) {
    try {
        when (args.singleOrNull()) {
            "coverage" -> coverage()
            "replay" -> replay()
            "errors" -> errors()
            "page" -> page()
            else -> throw IllegalArgumentException("use: TestMain coverage | replay | errors | page")
        }
    } catch (e: IllegalStateException) {
        System.err.println(e.message)
        exitProcess(1)
    }
}
