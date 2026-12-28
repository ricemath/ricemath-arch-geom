// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
import CRiceMathArchGeom

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case notFinite = 2
    case nullPointer = 3
    case panic = 4
    case unknown = 5
    case badStdDev = 6
    case badCorrelation = 7
    case unavailable = 8

    /// The name of the kind that the C library gives.
    public var name: String {
        String(cString: rm_archgeom_error_kind_name(rawValue))
    }
}

/// An error of the C library: the kind, the code, the field and the reason.
public struct ArchGeomError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The raw code: kind plus 256 times the place of the argument.
    public let code: Int32
    /// The name of the input that caused the error, or an empty text.
    public let field: String
    /// The reason in plain words.
    public let reason: String

    public var description: String { "\(kind.name): \(field): \(reason)" }

    init(code: Int32, field: String, reason: String) {
        self.code = code
        self.field = field
        self.reason = reason
        kind = ErrorKind(rawValue: rm_archgeom_error_kind(code)) ?? .unknown
    }

    static func count(_ field: String, expected: Int, found: Int) -> ArchGeomError {
        ArchGeomError(
            code: ErrorKind.invalidInput.rawValue, field: field,
            reason: "expected \(expected) numbers, found \(found)")
    }
}

private func text<T>(_ value: inout T) -> String {
    withUnsafeBytes(of: &value) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func callChecked(_ body: (UnsafeMutablePointer<rm_archgeom_error_detail>) -> Int32) throws {
    var detail = rm_archgeom_error_detail()
    let code = withUnsafeMutablePointer(to: &detail) { body($0) }
    if code != 0 {
        throw ArchGeomError(code: code, field: text(&detail.field), reason: text(&detail.reason))
    }
}

/// The version text of the C library.
public func libraryVersion() -> String {
    String(cString: rm_archgeom_version())
}

/// The kind of a roof.
public enum RoofKind: Int32, Sendable {
    case gable = 0
    case hip = 1
}

/// The text of the note of a measured result, or nil when there is no note.
public func noteText(_ note: Int32) -> String? {
    guard note != 0, let pointer = rm_arch_geom_note_text(note) else { return nil }
    return String(cString: pointer)
}

extension MeasuredOut {
    /// The text of the note, or nil when there is no note.
    public var noteText: String? { RiceMathArchGeom.noteText(note) }
}

extension MeasuredOutF32 {
    /// The text of the note, or nil when there is no note.
    public var noteText: String? { RiceMathArchGeom.noteText(note) }
}
