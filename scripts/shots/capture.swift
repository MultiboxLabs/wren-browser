// Captures a process's windows, and nothing else on the screen, as a PNG in
// sRGB at 2x, cropped to its largest window (scripts/shots/capture.ts).
//
//   capture <pid> <out.png>    prints the picture's size in pixels
//   capture --front <pid>      brings the process in front of the others, with the pointer out of the way
//   capture --display          prints where there is room for windows on the display to capture them on, as JSON

import AppKit
import ScreenCaptureKit

/// How long a capture may take, in seconds. It takes well under one.
let timeLimit = 10.0

func fail(_ message: String) -> Never {
  FileHandle.standardError.write(Data((message + "\n").utf8))
  exit(1)
}

@main
struct Capture {
  @MainActor static func main() async {
    // ScreenCaptureKit needs the process to have a connection to the window server.
    _ = NSApplication.shared
    guard CGPreflightScreenCaptureAccess() else {
      fail("Turn on Screen Recording for this terminal in System Settings, under Privacy & Security.")
    }
    // Off the main thread, and whether or not the script is still there: a
    // capture of an app that has quit never answers, and keeps every later
    // one waiting.
    DispatchQueue.global().asyncAfter(deadline: .now() + timeLimit) { fail("The screen capture did not answer.") }
    let arguments = CommandLine.arguments
    if arguments.dropFirst().first == "--display" { return printRoom() }
    if arguments.count == 3, arguments[1] == "--front", let pid = pid_t(arguments[2]) {
      guard let app = NSRunningApplication(processIdentifier: pid) else { fail("Wren is not running.") }
      // Off the window, or what is under the pointer is drawn hovered. At the
      // middle of the screen's edge, as its corners can be set to do things.
      let screen = CGDisplayBounds(CGMainDisplayID())
      CGWarpMouseCursorPosition(CGPoint(x: screen.maxX - 2, y: screen.midY))
      app.activate(options: [.activateAllWindows])
      return
    }
    guard arguments.count == 3, let pid = pid_t(arguments[1]) else { fail("usage: capture <pid> <out.png>") }
    do {
      try await capture(pid: pid, to: URL(fileURLWithPath: arguments[2]))
    } catch {
      fail("The capture failed: \(error.localizedDescription)")
    }
  }

  /// Prints the room for windows on the largest 2x display, in AppKit's screen
  /// coordinates, whichever display the user is working on.
  @MainActor static func printRoom() {
    let rooms = NSScreen.screens.filter { $0.backingScaleFactor == 2 }.map(\.visibleFrame)
    guard let room = rooms.max(by: { $0.width * $0.height < $1.width * $1.height }) else {
      fail("The shots need a 2x display, and there is none.")
    }
    print("{\"x\":\(room.minX),\"y\":\(room.minY),\"width\":\(room.width),\"height\":\(room.height)}")
  }

  static func capture(pid: pid_t, to file: URL) async throws {
    guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else {
      fail("Wren is not in front. Leave it there until the shots are taken.")
    }
    let content = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
    // Those with nothing in them, such as a window AppKit keeps for itself, are not to be seen.
    let windows = content.windows.filter {
      $0.owningApplication?.processID == pid && $0.windowLayer == 0 && $0.frame.width > 1
    }
    guard let largest = windows.max(by: { $0.frame.width * $0.frame.height < $1.frame.width * $1.frame.height })
    else { fail("Wren has no window on the screen.") }
    guard let display = content.displays.first(where: { $0.frame.contains(largest.frame) }) else {
      fail("Wren's window is not whole on one display.")
    }
    let filter = SCContentFilter(display: display, including: windows)
    guard filter.pointPixelScale == 2 else { fail("Wren's window is on a display that is not 2x.") }

    let settings = SCStreamConfiguration()
    settings.sourceRect = largest.frame.offsetBy(dx: -display.frame.minX, dy: -display.frame.minY)
    settings.width = Int(largest.frame.width * 2)
    settings.height = Int(largest.frame.height * 2)
    settings.showsCursor = false
    settings.captureResolution = .best
    settings.colorSpaceName = CGColorSpace.sRGB
    // A window in front of another keeps its shadow on it.
    settings.ignoreShadowsDisplay = windows.count == 1
    let image = try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: settings)
    guard let png = NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:]) else {
      fail("The capture is not a picture.")
    }
    try png.write(to: file)
    print("\(image.width) \(image.height)")
  }
}
