import Testing

@testable import KeyGlance

@MainActor
struct LayoutTests {
    @Test(arguments: [("moonlander", 72), ("voyager", 52)])
    func bundledLayoutHasUniqueKeys(name: String, count: Int) throws {
        let layout = try #require(LayoutStore.bundled(named: name))
        #expect(layout.keys.count == count)
        #expect(Set(layout.keys.map(\.id)).count == count)
    }

    @Test(arguments: ["moonlander", "voyager"])
    func everyLabelBelongsToAKey(name: String) throws {
        let layout = try #require(LayoutStore.bundled(named: name))
        let positions = Set(layout.keys.map { "\($0.row),\($0.col)" })
        for (index, labels) in layout.layers.enumerated() {
            #expect(Set(labels.keys).isSubset(of: positions), "Layer \(index) labels a key that does not exist")
        }
    }

    @Test(arguments: ["moonlander", "voyager"])
    func everyKeyFitsInsideTheLayout(name: String) throws {
        let layout = try #require(LayoutStore.bundled(named: name))
        for key in layout.keys {
            #expect(key.x >= 0 && key.y >= 0)
            #expect(key.x + key.w <= layout.width + 0.001 && key.y + key.h <= layout.height + 0.001)
        }
    }

    @Test(arguments: ["moonlander", "voyager"])
    func bundledLayoutNamesARegisteredDriver(name: String) throws {
        let layout = try #require(LayoutStore.bundled(named: name))
        #expect(Drivers.all[layout.driver] != nil)
    }

    @Test func labelFallsBackToTheLastLayer() throws {
        let layout = LayoutStore.bundled()
        let key = try #require(layout.keys.first)
        #expect(layout.label(layer: 99, key: key) == layout.label(layer: layout.layers.count - 1, key: key))
    }
}
