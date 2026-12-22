# Picacho in Simplified Chinese: a community translation of locales/en/bimi.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

bimi-couldnt-fetch-the-certificate = 无法取得标章凭证
bimi-the-certificate-address-isnt-valid = 标章凭证的网址无效
bimi-the-certificate-isnt-served-over-https = 标章凭证并非透过 HTTPS 提供
bimi-the-certificate-is-too-large = 标章凭证过大
bimi-the-certificate-cant-be-read = 无法读取标章凭证
bimi-the-certificate-isnt-vouched-for = 没有任何标章验证机构为此凭证背书（{ $error }）
bimi-the-certificate-isnt-for-bimi = 此凭证不是标章凭证
bimi-the-certificate-is-for-another-domain = 此标章凭证属于其他域名
bimi-the-certificate-carries-no-logo = 此标章凭证不含标志
bimi-the-certificate-was-revoked = 此标章凭证已遭撤销

bimi-the-certificate-isnt-valid = 此标章凭证无效
bimi-the-logo-is-too-large = 标志过大
bimi-the-logo-cant-be-drawn = 无法绘制标志
bimi-the-logo-isnt-svg-tiny-ps = 此标志参照了自身以外的内容，品牌标志不允许这么做
bimi-verified-mark = { $holder }（{ $domain }）的已验证标志，为注册商标
bimi-common-mark = { $holder }（{ $domain }）的已验证标志，为使用中的标章
bimi-no-logo-dmarc = 没有标志：此域名未强制运行 DMARC，或这封邮件未通过 DMARC
bimi-no-logo-published = 未发布标志
bimi-no-logo-self-asserted = 不显示标志：此域名的标志没有标章凭证
bimi-no-logo-invalid = 不显示标志：{ $why }
bimi-senders = 发件人
bimi-check-senders-when-messages-open = 打开邮件时检查发件人
bimi-check-senders-caption = 检查 DKIM、SPF 和 DMARC，并在不事先询问的情况下显示已验证的品牌标志（BIMI）。查找会连到各发件人的 DNS，对方可能因此得知你何时打开了它的邮件。

sender-pictures-contacts = 显示联系人照片

sender-pictures-contacts-caption = 来自你的通讯录，适用于有照片的联系人。

sender-pictures-directory = 显示你所在组织的照片

sender-pictures-directory-caption = 同事的照片，来自 Microsoft 365、Exchange、Google Workspace 或 LDAP 目录，以及你的 Google 账户写信联系过的人。

sender-pictures-needs-permission = { $account } 需要先获得你的许可。

sender-pictures-allow = 允许

sender-pictures-not-this-account = 只有 Microsoft 365 和 Google 账户需要此许可。

sender-pictures-gravatar = 在 Gravatar 上查找照片

sender-pictures-gravatar-caption = 会向 Gravatar 发送每个发件人地址的哈希值，因此它可能得知谁在给你写信。

sender-pictures-icons = 显示网站图标

sender-pictures-icons-caption = 以方形显示，因为它们未经验证。

sender-pictures-icons-through = 图标获取方式

sender-pictures-through-duckduckgo = DuckDuckGo

sender-pictures-through-service = 你自己的服务

sender-pictures-through-website = 各网站

sender-pictures-through-duckduckgo-caption = 网站看不到你的地址。DuckDuckGo 会知道哪些域名给你写信。

sender-pictures-through-service-caption = 它的 https 地址，在域名的位置写 {"{domain}"}。

sender-pictures-through-website-caption = 各网站可能得知其邮件何时送达给你。

sender-pictures-service-save = 使用

sender-pictures-service-in-use = 正在使用 { $service }

sender-pictures-service-invalid = 请输入包含 {"{domain}"} 的 https 地址。

sender-pictures-libravatar = 在 Libravatar 上查找照片

sender-pictures-libravatar-caption = 会向 Libravatar（或发件人自己运行服务的域名）发送每个发件人地址的哈希值。

sender-pictures-refresh = 刷新发件人照片

sender-pictures-hide = 隐藏发件人照片

sender-pictures-show = 显示发件人照片

sender-pictures-kept = 发件人照片

sender-pictures-kept-caption = 保存在此设备上。清除后会重新查找每个发件人。

sender-pictures-clear = 清除

sender-pictures-cleared = 已清除发件人照片。

sender-pictures-verified-logo = 已验证的标志

sender-pictures-website-icon = 网站图标
