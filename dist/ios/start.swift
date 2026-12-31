// Смуга завантаження поверх заставки, доки рушій готує графіку.
// Рушій у цей час займає головний потік, тому рух смуги й цифр віддано системі наперед:
// вона показує їх сама. Скільки це триватиме, видно з попереднього запуску.
import UIKit

private final class PopilStart: NSObject {
    static let me = PopilStart()
    private var win: UIWindow?
    private var began = Date()
    private var last = Date()
    private var calm = 0
    private var stuck = false
    private var timer: Timer?
    private var kept = false

    func listen() {
        for n in [UIScene.willConnectNotification, UIScene.didActivateNotification, UIApplication.didBecomeActiveNotification] {
            NotificationCenter.default.addObserver(self, selector: #selector(show), name: n, object: nil)
        }
    }

    @objc private func show(_ n: Notification) {
        guard win == nil, !kept else { return }
        let all = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        guard let scene = (n.object as? UIWindowScene) ?? all.first else { return }
        began = Date()
        last = began
        let w = UIWindow(windowScene: scene)
        w.windowLevel = .alert + 1
        w.isUserInteractionEnabled = false
        let c = PopilCover()
        w.rootViewController = c
        w.isHidden = false
        win = w
        let was = UserDefaults.standard.double(forKey: "popil.start")
        c.first = was < 1
        c.total = was < 1 ? 45 : max(2, was)
        w.layoutIfNeeded()
        c.run()
        CATransaction.flush()
        timer = Timer.scheduledTimer(withTimeInterval: 0.1, repeats: true) { [weak self] _ in self?.tick() }
    }

    /// Коли головний потік знову дихає рівно, рушій уже малює сам.
    private func tick() {
        let now = Date()
        let gap = now.timeIntervalSince(last)
        last = now
        if gap > 0.6 { stuck = true }
        calm = gap < 0.35 ? calm + 1 : 0
        let all = now.timeIntervalSince(began)
        guard (stuck && calm >= 8) || (calm >= 40) else { return }
        timer?.invalidate()
        kept = true
        UserDefaults.standard.set(all, forKey: "popil.start")
        let w = win
        UIView.animate(withDuration: 0.35, animations: { w?.alpha = 0 }) { _ in
            w?.isHidden = true
            self.win = nil
        }
    }
}

private final class PopilCover: UIViewController {
    var total = 45.0
    var first = true
    private let art = UIImageView()
    private let back = CALayer()
    private let bar = CALayer()
    private let num = CALayer()
    private let what = UILabel()

    override var supportedInterfaceOrientations: UIInterfaceOrientationMask { .landscape }
    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { true }

    override func viewDidLoad() {
        view.backgroundColor = UIColor(red: 0.05, green: 0.04, blue: 0.05, alpha: 1)
        art.image = UIImage(named: "SplashImage") ?? UIImage(contentsOfFile: Bundle.main.path(forResource: "splash", ofType: "png") ?? "")
        art.contentMode = .scaleAspectFill
        art.clipsToBounds = true
        view.addSubview(art)
        what.textColor = UIColor(red: 1, green: 0.78, blue: 0.4, alpha: 1)
        what.font = .systemFont(ofSize: 17, weight: .semibold)
        what.shadowColor = .black
        what.shadowOffset = CGSize(width: 0, height: 1)
        view.addSubview(what)
        back.backgroundColor = UIColor(white: 0, alpha: 0.6).cgColor
        back.borderColor = UIColor(red: 0.6, green: 0.42, blue: 0.2, alpha: 1).cgColor
        back.borderWidth = 1
        back.cornerRadius = 5
        bar.backgroundColor = UIColor(red: 0.85, green: 0.5, blue: 0.2, alpha: 1).cgColor
        bar.cornerRadius = 4
        bar.anchorPoint = CGPoint(x: 0, y: 0.5)
        num.contentsGravity = .left
        num.contentsScale = 2
        view.layer.addSublayer(back)
        view.layer.addSublayer(bar)
        view.layer.addSublayer(num)
    }

    override func viewDidLayoutSubviews() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        let b = view.bounds
        art.frame = b
        let x = max(view.safeAreaInsets.left, 24) + 24
        let w = min(420, b.width - 2 * x)
        let y = b.height - max(view.safeAreaInsets.bottom, 12) - 44
        what.frame = CGRect(x: x, y: y - 30, width: b.width - 2 * x, height: 24)
        back.frame = CGRect(x: x, y: y, width: w, height: 12)
        bar.bounds.size.height = 10
        bar.position = CGPoint(x: x + 1, y: y + 6)
        num.frame = CGRect(x: x, y: y + 16, width: 360, height: 24)
        CATransaction.commit()
    }

    private func left(_ s: Double) -> String {
        s >= 60 ? "лишилося близько \(Int((s / 60).rounded(.up))) хв" : "лишилося близько \(max(1, Int(s.rounded(.up)))) с"
    }

    func run() {
        what.text = first ? "Перший запуск: готую графіку для твого iPhone" : "Готую графіку"
        let w = back.bounds.width - 2
        // до 95 % рівно, а далі дедалі повільніше: оцінка могла бути замала
        let long = total * 4
        let steps: [(Double, Double)] = [(0, 0), (total * 0.95, 0.95), (total * 1.5, 0.98), (long, 0.99)]
        let a = CAKeyframeAnimation(keyPath: "bounds.size.width")
        a.values = steps.map { max(1, w * $0.1) }
        a.keyTimes = steps.map { NSNumber(value: $0.0 / long) }
        a.duration = long
        a.fillMode = .forwards
        a.isRemovedOnCompletion = false
        bar.add(a, forKey: "w")
        var pics: [CGImage] = []
        var at: [NSNumber] = []
        let font: [NSAttributedString.Key: Any] = [.font: UIFont.monospacedDigitSystemFont(ofSize: 15, weight: .medium), .foregroundColor: UIColor.white]
        let f = UIGraphicsImageRendererFormat()
        f.scale = 2
        let r = UIGraphicsImageRenderer(size: CGSize(width: 360, height: 24), format: f)
        for k in 0..<48 {
            let p = Double(k) * 2
            let t = p / 100 * total
            let s = k == 47 ? "95 %  ще трохи" : "\(Int(p)) %  " + left(total - t)
            guard let i = r.image(actions: { _ in (s as NSString).draw(at: CGPoint(x: 0, y: 2), withAttributes: font) }).cgImage else { continue }
            pics.append(i)
            at.append(NSNumber(value: t / long))
        }
        at.append(1)
        let n = CAKeyframeAnimation(keyPath: "contents")
        n.values = pics
        n.keyTimes = at
        n.calculationMode = .discrete
        n.duration = long
        n.fillMode = .forwards
        n.isRemovedOnCompletion = false
        num.add(n, forKey: "n")
    }
}

@_cdecl("popil_start") public func popilStart() {
    PopilStart.me.listen()
}
