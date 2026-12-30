# Email without subscriptions

[mailcow](https://docs.mailcow.email) gives mailboxes, webmail, spam filter and SMTP on a server of the
client. The website sends through it.

## Is it right for them?

- It needs its own server: 6 GB of memory and 1 GB of swap at least, 8 GB for five to ten people, 20 GB of
  disk before any mail, and a real virtual machine (not OpenVZ or LXC). Do not put it beside the website.
- Someone must update it every month. If nobody will, say so before installing it.
- Many providers block port 25 on new servers. Ask them to open it **before** paying for the year.
- A new address has no reputation. Large providers may put the first messages in spam for some weeks.

If the business already has working mailboxes with SMTP, use them for the website. That is also free.

## Steps

1. Server with a fixed IP. Its reverse DNS (PTR) says `mail.example.com`, for IPv4 and IPv6. The provider sets it.
2. DNS: `A`/`AAAA` for `mail`, `MX`, `autodiscover` and `autoconfig`, SPF, DKIM (the panel makes it) and DMARC.
   Begin DMARC with `p=none` and reports, read them for two weeks, then `quarantine`, then `reject`.
3. Install from the official documentation, current version. Do not copy commands from memory.
4. Ports 25, 465, 587, 993, 80 and 443 open. The panel with two-factor sign-in.
5. A mailbox only for the website (`citas@`), with an **app password** limited to SMTP. That goes in `SMTP_URL`.
6. Send to Gmail, Outlook and one more. Look at the headers: SPF, DKIM and DMARC must say `pass`.
7. Include its data in the copies and in the monitoring.

The user types passwords and pays the server. Never ask for them in the chat.
