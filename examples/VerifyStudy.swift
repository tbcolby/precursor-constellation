// Foundation-only compatibility probe. Rust replay remains authoritative.
import Foundation

struct Study: Decodable {
    struct Design: Decodable {
        let panels: Int
        let focal_mm: Int
    }
    struct Timing: Decodable {
        let seconds, work_s, switch_s: Int
    }
    struct Progress: Decodable {
        let completed: Int
    }
    struct Path: Decodable {
        let tiles: [Int]
        let covered_pct: Double
    }
    struct Interrupted: Decodable {
        let failed: Int
        let usable_pct: Double
    }
    let interrupted: Interrupted
    let schema, source, a_code, b_code: String
    let a, b: Design
    let clock: Timing
    let stop: Progress
    let route: Path
    let missing: [Int]
    let missing_pct: Double

    static func validCode(_ code: String) -> Bool {
        let d = code.utf8.map { Int($0) - 48 }
        guard d.count == 7, d.first == 1, d.allSatisfy({ (0...9).contains($0) }) else { return false }
        let payload = d[1...5].reduce(0) { 10 * $0 + $1 }
        var sum = 0
        for (index, digit) in d.enumerated() {
            let n = index.isMultiple(of: 2) ? digit : digit * 2
            sum += n / 10 + n % 10
        }
        return payload < 36720 && sum % 10 == 0
    }
    var plausible: Bool {
        guard schema == "constellation.study.v1", source == "simulated",
              Self.validCode(a_code), Self.validCode(b_code),
              (1...300).contains(a.panels), (1...300).contains(b.panels),
              (0...14400).contains(clock.seconds),
              [2, 5, 8, 15, 30].contains(clock.work_s), [0, 2, 5, 10].contains(clock.switch_s),
              (0...100).contains(route.covered_pct), (0...100).contains(missing_pct)
        else { return false }
        let n = (clock.seconds + clock.switch_s) / (clock.work_s + clock.switch_s)
        let attempts = Set(route.tiles.prefix(n))
        return interrupted.failed == Set(missing).intersection(attempts).count
            && (0...100).contains(interrupted.usable_pct)
            && interrupted.usable_pct <= route.covered_pct + 1e-8
            && stop.completed == min(n, b.panels)
            && route.tiles.sorted() == Array(1...b.panels)
            && Set(missing).sorted() == missing
            && missing.allSatisfy { (1...b.panels).contains($0) }
    }
}

let data = FileHandle.standardInput.readData(ofLength: 32769)
guard data.count <= 32768,
      let study = try? JSONDecoder().decode(Study.self, from: data), study.plausible
else {
    print("Rejected study header, route or progress")
    exit(1)
}
print("SIM • B \(study.b_code) • \(study.b.focal_mm) mm • \(study.stop.completed)/\(study.b.panels) attempts • \(study.interrupted.failed) failed • \(study.missing.count) outages in full grid")
