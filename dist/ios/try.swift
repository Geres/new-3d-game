import UIKit
@main final class App: UIResponder, UIApplicationDelegate {
    var window: UIWindow?
    func application(_ a: UIApplication, didFinishLaunchingWithOptions o: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        window = UIWindow(frame: UIScreen.main.bounds)
        let c = UIViewController(); c.view.backgroundColor = .systemGreen
        window?.rootViewController = c; window?.makeKeyAndVisible()
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { let e = Date() + 14; while Date() < e { _ = sqrt(2.0) } }
        return true
    }
}
