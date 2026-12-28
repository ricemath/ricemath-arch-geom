import Foundation
import RiceMathArchGeom
import XCTest

/// Replays the case files that the Java replay reads, at the same tolerances.
final class ReplayTests: XCTestCase {
    nonisolated(unsafe) static var rows: [String: Int] = [:]
    nonisolated(unsafe) static var noCall: Set<String> = []

    static func number(_ text: String) -> Double {
        guard let value = Double(text.lowercased()) else {
            XCTFail("not a number: \(text)")
            return .nan
        }
        return value
    }

    func replay(_ path: String, float: Bool) throws {
        let eps = float ? Double(Float.ulpOfOne) : Double.ulpOfOne
        var header = true
        for line in try RepoFiles.read(path).split(separator: "\n", omittingEmptySubsequences: false) {
            if line.hasPrefix("#") || line.allSatisfy({ $0 == " " }) { continue }
            let c = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            if header {
                XCTAssertEqual(
                    line, "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx",
                    "columns of \(path)")
                header = false
                continue
            }
            guard c.count == 10, c[1] == "-" else { continue }
            let args = c[3].split(separator: ",").map { Self.number(String($0)) }
            let at = "\(float ? "f32" : "f64") \(c[0]) \(c[2])"
            var expected = c[5]
            if c[0] == "overhang_fins_shade" {
                expected = expected.replacingOccurrences(of: "window_width", with: "width")
                    .replacingOccurrences(of: "window_height", with: "height")
            }
            do {
                let values = float ? try replayCallF32(c[0], args) : try replayCallF64(c[0], args)
                guard let values else {
                    Self.noCall.insert(c[0])
                    continue
                }
                Self.rows[c[0] + (float ? "/f32" : "/f64"), default: 0] += 1
                if expected != "-" {
                    XCTFail("\(at): want \(expected) got a result")
                    continue
                }
                var y = values[Int(c[4]) ?? 0]
                if c[0] == "overhang_fins_shade" { y *= args[5] * args[6] }
                let oracle = Self.number(c[6])
                let bound = Self.number(c[8]) * eps * Self.number(c[7])
                XCTAssertTrue(abs(y - oracle) <= bound, "\(at): got \(y) oracle \(oracle) bound \(bound)")
                if c[9] != "-" {
                    let x = Self.number(c[9])
                    XCTAssertTrue(abs(y - x) <= bound + abs(x - oracle), "\(at): route x got \(y) x \(x)")
                }
            } catch let error as ArchGeomError {
                if expected.hasPrefix("InvalidInput:") {
                    XCTAssertTrue(
                        error.kind == .invalidInput && error.field == String(expected.dropFirst(13)),
                        "\(at): want \(expected) got \(error)")
                } else {
                    XCTAssertTrue(expected == "NotFinite" && error.kind == .notFinite,
                        "\(at): want \(expected) got \(error)")
                }
            }
        }
    }

    func testReplayOfTheJavaCaseFiles() throws {
        try replay("tests/fixtures/cases.tsv", float: false)
        try replay("tests/fixtures/cases_f32.tsv", float: true)
        for file in ["stair_winder", "stair_headroom", "rust/rafter_cuts", "rust/framing",
                     "rust/shade_window"] {
            try replay("tests/data/\(file).tsv", float: false)
            try replay("tests/data/\(file)_f32.tsv", float: true)
        }
        for name in ["pitch_angle", "stair_check", "polygon_props", "shadow_angles", "hip_valley",
                     "arc_from_chord_rise", "fin_shade"] {
            XCTAssertGreaterThan(Self.rows[name + "/f64", default: 0], 0, "no f64 rows of \(name)")
            XCTAssertGreaterThan(Self.rows[name + "/f32", default: 0], 0, "no f32 rows of \(name)")
        }
        let total = Self.rows.values.reduce(0, +)
        XCTAssertGreaterThan(total, 100, "too few rows replayed")
        print("replay: \(total) rows compared")
        let listed = try RepoFiles.read("swift/not-in-this-package.tsv")
        for name in Self.noCall.sorted() {
            let reason = listed.split(separator: "\n").first { $0.hasPrefix("rm_archgeom_\(name)\t") }
            print("replay: no Swift call for \(name): \(reason.map { String($0.split(separator: "\t")[1]) } ?? "no replay call is written")")
        }
        let seen = Set(Self.rows.keys.map { $0.split(separator: "/")[0] }.map(String.init))
        for name in replayNames where !seen.contains(name) {
            print("replay: no case data for \(name): the case files have no row for this function")
        }
    }
}
