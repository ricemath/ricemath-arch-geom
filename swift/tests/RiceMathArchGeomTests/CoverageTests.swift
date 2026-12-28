import Foundation
import XCTest

/// Every function of the C headers has a call in the wrapper or a line with a reason.
final class CoverageTests: XCTestCase {
    static let headers = [
        "capi/include/ricemath_archgeom.h", "capi/include/ricemath_arch_geom_uncertain.h",
    ]

    /// Reads the function names that the header texts declare.
    static func names(in headerText: String) -> [String] {
        var found: [String] = []
        for line in headerText.split(separator: "\n") {
            let isFunction = line.hasPrefix("int32_t rm_") || line.hasPrefix("const char *rm_")
            guard isFunction, let open = line.firstIndex(of: "(") else { continue }
            let head = line[..<open]
            if let name = head.split(whereSeparator: { $0 == " " || $0 == "*" }).last {
                found.append(String(name))
            }
        }
        return found
    }

    /// Returns the names that have no call in the sources and no line in the list.
    static func uncovered(names: [String], sources: String, listed: Set<String>) -> [String] {
        names.filter { !sources.contains("\($0)(") && !listed.contains($0) }
    }

    func testEveryHeaderFunctionIsCalledOrListed() throws {
        var names: [String] = []
        for header in Self.headers {
            names += Self.names(in: try RepoFiles.read(header))
        }
        XCTAssertFalse(names.isEmpty, "the headers gave no function name")
        var sources = ""
        for file in try RepoFiles.swiftFiles(in: "swift/Sources/RiceMathArchGeom") {
            sources += try RepoFiles.read(file)
        }
        var listed = Set<String>()
        var reasons = 0
        for line in try RepoFiles.read("swift/not-in-this-package.tsv").split(separator: "\n") {
            let columns = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(columns.count, 2, "bad line in not-in-this-package.tsv: \(line)")
            guard columns.count == 2 else { continue }
            XCTAssertFalse(columns[1].isEmpty, "no reason for \(columns[0])")
            XCTAssertTrue(names.contains(String(columns[0])), "unknown function \(columns[0])")
            XCTAssertFalse(sources.contains("\(columns[0])("), "listed but called: \(columns[0])")
            listed.insert(String(columns[0]))
            reasons += 1
        }
        let missing = Self.uncovered(names: names, sources: sources, listed: listed)
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing)")
        print("coverage: \(names.count - reasons) functions called, \(reasons) listed with a reason")
    }

    func testAMissingFunctionIsNamed() {
        let header = "int32_t rm_archgeom_new_thing(double a, double *out, void *detail);\n"
            + "const char *rm_archgeom_version(void);\n"
        let names = Self.names(in: header)
        XCTAssertEqual(names, ["rm_archgeom_new_thing", "rm_archgeom_version"])
        let missing = Self.uncovered(
            names: names, sources: "rm_archgeom_version()", listed: [])
        XCTAssertEqual(missing, ["rm_archgeom_new_thing"])
        let listed = Self.uncovered(
            names: names, sources: "rm_archgeom_version()", listed: ["rm_archgeom_new_thing"])
        XCTAssertTrue(listed.isEmpty)
    }
}
