import RiceMathArchGeom
import XCTest

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try pitchAngle(rise: -1.0, run: 4.0)) { error in
            guard let error = error as? ArchGeomError else { return XCTFail("wrong type") }
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.field, "rise")
            XCTAssertFalse(error.reason.isEmpty)
            XCTAssertEqual(error.code / 256, 1)
        }
    }

    func testNotFiniteInput() {
        XCTAssertThrowsError(try slopeFactor(pitch: Double.nan)) { error in
            XCTAssertNotNil(error as? ArchGeomError)
        }
    }

    func testFloatFormThrowsToo() {
        XCTAssertThrowsError(try pitchAngle(rise: Float(-1), run: Float(4))) { error in
            XCTAssertEqual((error as? ArchGeomError)?.kind, .invalidInput)
        }
    }

    func testEmptyVertexListIsAnError() {
        XCTAssertThrowsError(try polygonProps(vertices: [Double]())) { error in
            XCTAssertNotNil(error as? ArchGeomError)
        }
    }

    func testWrongCountOfFixedArrayIsAnError() {
        XCTAssertThrowsError(try truncatedPrismVolume(vertices: [0.0, 0.0, 1.0], heights: [1.0, 1.0, 1.0])) {
            XCTAssertEqual(($0 as? ArchGeomError)?.field, "vertices")
        }
    }

    func testSuccessAndVersion() throws {
        XCTAssertEqual(try pitchAngle(rise: 1.0, run: 1.0), Double.pi / 4, accuracy: 1e-15)
        XCTAssertFalse(libraryVersion().isEmpty)
        XCTAssertEqual(ErrorKind.invalidInput.name.isEmpty, false)
    }

    func testMeasuredResultHasStdDevAndNote() throws {
        let result = try pitchAngle(
            rise: Measured(value: 3.0, stdDev: 0.01), run: Measured(value: 4.0, stdDev: 0.01))
        XCTAssertEqual(result.value, 0.6435011087932844, accuracy: 1e-12)
        XCTAssertGreaterThan(result.stdDev, 0)
        XCTAssertNil(result.noteText)
        XCTAssertNotNil(noteText(1))
    }

    func testStructInputAndResult() throws {
        let limits = StairLimits(
            riserMin: 0.1, riserMax: 0.2, treadMin: 0.2, treadMax: 0.4, stepSumMin: 0.5,
            stepSumMax: 0.7)
        let check = try stairCheck(riser: 0.17, tread: 0.28, limits: limits)
        XCTAssertTrue(check.allOk)
        XCTAssertEqual(check.values, [1, 1, 1, 1])
        let roof = try roofAreas(kind: .gable, length: 10.0, width: 6.0, pitch: 0.5, overhang: 0.3)
        XCTAssertGreaterThan(roof.roofArea, roof.planArea)
    }
}
