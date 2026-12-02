// Printing for Rust (src/ios.rs `print_pdf`): the message, laid out and
// written as a PDF by Rust (src/display/html/print.rs), handed to
// UIPrintInteractionController, which shows the system's print dialog with
// its preview, AirPrint printers, paper and copies. The PDF is copied here
// before the call returns, kept only while the dialog shows, and never
// written to disk.

import UIKit

/// `picacho_ios_print`'s answers; src/ios.rs reads the same numbers.
enum PicachoPrintAnswer {
    static let shown: Int32 = 0
    static let unavailable: Int32 = 1
    static let noWindow: Int32 = 2
    static let unprintable: Int32 = 3
    static let failed: Int32 = 4
}

@MainActor
enum PicachoPrint {
    /// The print dialog's delegate while it shows (the controller holds
    /// its delegate weakly).
    private static var delegate: Parent?

    /// Shows the print dialog for `pdf` over the window in front.
    static func print(_ pdf: Data, title: String, landscape: Bool) -> Int32 {
        guard UIPrintInteractionController.isPrintingAvailable else {
            return PicachoPrintAnswer.unavailable
        }
        guard UIPrintInteractionController.canPrint(pdf) else {
            return PicachoPrintAnswer.unprintable
        }
        guard let top = picachoTopController(), top.viewIfLoaded?.window != nil, let view = top.view
        else {
            return PicachoPrintAnswer.noWindow
        }
        let controller = UIPrintInteractionController.shared
        // One dialog at a time: a print asked for while another's dialog
        // shows replaces it.
        controller.dismiss(animated: false)
        let info = UIPrintInfo(dictionary: nil)
        info.outputType = .general
        info.jobName = title.isEmpty ? "Picacho" : title
        info.orientation = landscape ? .landscape : .portrait
        controller.printInfo = info
        controller.printingItem = pdf
        let parent = Parent(top)
        delegate = parent
        controller.delegate = parent
        let done: UIPrintInteractionController.CompletionHandler = { controller, _, error in
            if let error {
                NSLog("Picacho couldn't print: %@", error.localizedDescription)
            }
            // The message's PDF goes with the dialog.
            if controller.delegate === parent {
                controller.printingItem = nil
                controller.delegate = nil
                PicachoPrint.delegate = nil
            }
        }
        let presented: Bool
        if top.traitCollection.userInterfaceIdiom == .pad {
            // An iPad shows the dialog in a popover. Print is chosen from
            // a menu GPUI draws, which UIKit can't point at: from the
            // middle of the window.
            let bounds = view.bounds
            presented = controller.present(
                from: CGRect(x: bounds.midX, y: bounds.midY, width: 1, height: 1),
                in: view, animated: true, completionHandler: done)
        } else {
            presented = controller.present(animated: true, completionHandler: done)
        }
        if !presented {
            controller.printingItem = nil
            controller.delegate = nil
            delegate = nil
            return PicachoPrintAnswer.failed
        }
        return PicachoPrintAnswer.shown
    }

    /// Shows an iPhone's print sheet over the window Print was chosen in
    /// (an iPad may show several of Picacho's), not just the key window's.
    private final class Parent: NSObject, UIPrintInteractionControllerDelegate {
        private weak var controller: UIViewController?
        init(_ controller: UIViewController) {
            self.controller = controller
        }
        func printInteractionControllerParentViewController(
            _ printInteractionController: UIPrintInteractionController
        ) -> UIViewController? {
            controller
        }
    }
}

@_cdecl("picacho_ios_print_available")
public func picachoIosPrintAvailable() -> Bool {
    return picachoOnMain { UIPrintInteractionController.isPrintingAvailable }
}

@_cdecl("picacho_ios_print")
public func picachoIosPrint(
    _ pdf: UnsafePointer<UInt8>?, _ len: Int, _ title: UnsafePointer<UInt8>?, _ titleLen: Int,
    _ landscape: Bool
) -> Int32 {
    guard let pdf, len > 0 else { return PicachoPrintAnswer.unprintable }
    // Copied here, on Rust's thread: the main thread only shows the dialog.
    let data = Data(bytes: pdf, count: len)
    let title = picachoString(title, titleLen)
    return picachoOnMain { PicachoPrint.print(data, title: title, landscape: landscape) }
}
