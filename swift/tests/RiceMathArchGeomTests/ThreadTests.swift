import RiceMathArchGeom
import XCTest

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameResult() async throws {
        let expected = try pitchAngle(rise: 3.0, run: 4.0)
        let sums = await withTaskGroup(of: [Double].self) { group in
            for _ in 0..<4 {
                group.addTask {
                    (0..<2000).map { _ in (try? pitchAngle(rise: 3.0, run: 4.0)) ?? -1 }
                }
            }
            var all: [[Double]] = []
            for await values in group { all.append(values) }
            return all
        }
        XCTAssertEqual(sums.count, 4)
        for values in sums {
            XCTAssertEqual(values.count, 2000)
            XCTAssertTrue(values.allSatisfy { $0 == expected })
        }
    }

    func testFourThreadsWithErrorsKeepTheirOwnDetail() async {
        let fields = await withTaskGroup(of: String.self) { group in
            for index in 0..<4 {
                group.addTask {
                    do {
                        _ = try pitchAngle(rise: index % 2 == 0 ? -1.0 : 1.0, run: index % 2 == 0 ? 1.0 : -1.0)
                    } catch let error as ArchGeomError {
                        return error.field
                    } catch { return "other" }
                    return "none"
                }
            }
            var all: [String] = []
            for await field in group { all.append(field) }
            return all.sorted()
        }
        XCTAssertEqual(fields, ["rise", "rise", "run", "run"])
    }
}
