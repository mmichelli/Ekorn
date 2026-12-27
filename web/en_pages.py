"""The English twins of the pages in pages.py that en.py does not already have.

Translated from pages.py.  Link to another English page with e("<page>"), to a chapter of the English
guide with ge("<norwegian slug>", text).
"""
from build import (DOCS, LOOKED_UP_EN, META, NAME, NET_EN, REPO, a, cards, closing, e, facts, faq_block, ge, job, kv, limits_line,
                   page_head, rows, shot, table)

UPSTREAM = "https://github.com/olefredrik/Bodil"
WENCHE = "https://github.com/olefredrik/Wenche"
PRE = 'style="background:var(--paper);box-shadow:0 0 0 1px var(--line);border-radius:14px;padding:1rem 1.2rem;overflow-x:auto;font:400 .9rem/1.6 ui-monospace,Menlo,Consolas,monospace"'


def more_link(page, label):
    """The English counterpart of build.more(), which links to the Norwegian site."""
    return f'<p class="more-link">{a(e(page), label)}</p>'


def where_panel():
    return kv("Where your data is kept", [
        ("The accounts and the bank file", "In a folder on your own computer", True),
        ("The supporting documents", "In the same folder", True),
        ("Your national identity number", "Never in the accounts, the minutes or the log", True),
        ("The backups", "Encrypted, in storage places you choose", True),
        ("The internet", "Used only when you ask", True),
        ("The submission", "Goes from the app once you have confirmed it", False),
    ], "From the app, the submission goes straight from your computer to the authorities, with no go-between that gets to see the figures or the national identity number. " + a(e("private"), "Read what leaves your computer, and when") + ".")


STATUS = [
    ("All the work on the year: the guide’s questions, the supporting documents, the review file for your accountant, the minutes, the figures and files for the authorities, the lock and the encrypted copy", "Done, both in the terminal (<code>ekorn</code>) and in the Linux app (<code>ekorn-app</code>)"),
    ("The Linux app with a window (GTK 4 and libadwaita)", "Done"),
    ("An app with a window for Mac and Windows", "Done. The Mac app needs macOS 14 or later, and the Windows app runs on Windows 10 and 11. They have the same screens as the Linux app and read the same files"),
    ("Ready-made downloads", "On Releases on GitHub from version 1.6.1: an installer for Windows, a disk image for Mac and a package for Linux, each with a signed attestation to check the file against. The apps are not signed with Apple or Microsoft, so the computer asks whether you trust them the first time you open them"),
    ("Submitting from the app", "Built for the shareholder register return, the annual accounts and the tax return, from the terminal (<code>ekorn send</code>) and from the window (“Submit”). It has been tried against recorded replies from the authorities’ services, but no one has yet made a real filing with it. So send to the authorities’ test environment the first time. The real submission opens once you have seen what will be sent and typed in the company’s organisation number. First you must do a one-off set-up with Maskinporten, the government service that lets a program log in to the authorities on the company’s behalf. You complete the annual accounts and the tax return in Altinn with BankID"),
    ("Backups", "Done. Each locked year is copied, encrypted, to at least three storage places of your choosing (folders, S3 storage in Norway or a friend’s storage place). The copies are checked every year, and you get a sheet that explains how to get them back"),
    ("The note on shares in the annual accounts", "Made and sent with the annual accounts when the company owns “other shares” (andre aksjer)"),
    ("Operating companies with employees, sales or VAT", "Outside what {N} does, and not coming"),
]


def status_table():
    return table(["", "How far it has come"], STATUS, "status")


# ---- Does it fit? -------------------------------------------------------------

META[("en", "check")] = (f"Does {NAME} suit your holding company? Seven questions decide it",
                         f"Seven yes-or-no questions that show whether {NAME} can keep your company’s books, or whether you should use an accountant this year.",
                         "Does it fit your company?")


def check():
    qs = [
        ("Does the company own shares in other companies, and does it have a bank account?",
         "A passive holding company consists of shares in other companies and money in the bank.",
         "If the answer is yes, go on. If it is no, the company is not a holding company in the sense {N} gives the word."),
        ("Does the company have employees or an auditor, or does it pay salaries?",
         "Salaries bring employer’s national insurance contributions, tax deductions and reports of their own to the authorities, and none of that is on the fixed list of events {N} can book. If the company has an auditor, its annual accounts must be filed as audited, and {N} files them only as unaudited. Most small holding companies have opted out of an audit, and the Central Coordinating Register (Enhetsregisteret) shows whether yours has.",
         "If the answer is yes, {N} does not fit. If it is no, go on."),
        ("Does the company sell anything or send invoices, or is it registered for VAT?",
         "Then it is an operating company. {N} has no accounts for sales or VAT, and never will.",
         "If the answer is yes, {N} does not fit. If it is no, go on."),
        ("Does the company have an overdraft facility or more than one bank account, or was its account overdrawn on 31 December?",
         "An ordinary bank loan repaid in instalments is something {N} books, taking the instalments and the interest from the bank’s annual statement. An overdraft facility, a construction loan and a loan in another currency it cannot book, and if the account is overdrawn at the end of the year, the guide stops. {N} also keeps the books for one bank account only, so a savings account stops the year in the same way. The exception is an account with a broker, which is booked from the file of the year’s movements there.",
         "If the answer is yes, you should use an accountant. If it is no, go on."),
        ("Has the company lent money to you or to someone close to you?",
         "A loan from the company to a shareholder is governed by rules of its own in both aksjeloven (the Limited Liability Companies Act) and skatteloven (the Tax Act), and the guide stops when it meets one. A long-term loan to a subsidiary, or to a company that neither you nor your close family controls, {N} does book. A loan the other way, from you to the company, {N} books when it is interest-free. If it carries interest, the guide stops.",
         "If the answer is yes, you should use an accountant. If it is no, go on."),
        ("Does the company own anything besides shares, units in Norwegian equity funds, loans to other companies and money in the bank?",
         "Property, bonds, funds other than Norwegian equity funds and other investments cannot be booked. {N} knows shareholdings in subsidiaries, associated companies and other companies, listed shares and units in Norwegian equity funds held in an account with a broker, loans the company has given to another company, and money in the bank.",
         "If the answer is yes, you should use an accountant. If it is no, go on."),
        ("Has the share capital been reduced this year, has the company been part of a merger or a demerger, or does it own shares in a company outside the EEA, or unlisted shares in any foreign company?",
         "An increase in share capital in which the shareholders pay in money for new shares is something {N} books, and so is a repayment of paid-in share premium. A reduction of the share capital, a merger, a demerger and a contribution in anything other than money it does not book. Listed shares in other EEA countries are booked from the account with the broker, but shares in a company outside the EEA, an American one for instance, and unlisted shares in any foreign company can fall outside the participation exemption (fritaksmetoden), the rule that exempts a company’s income from shares from tax. Where a company is resident is not in the bank file, so the guide asks you at the end of the year and stops when the answer is yes.",
         "If the answer is yes, you should use an accountant. If it is no, the company fits."),
    ]
    items = "".join(f'<li><h3>{q}</h3><p>{why}</p><p class="yes">{yes}</p></li>' for q, why, yes in qs)
    return page_head("Does it fit your company?", "Answer seven questions before you begin. It takes two minutes, and it spares you finding out halfway through the year that the company does not fit.", "accountant", "The squirrel and an owl in glasses going over a checklist together") + f"""
<ol class="check">{items}</ol>
<div class="verdict">
  <div><h3>Yes to the first question and no to all the others</h3><p>Then the company is a passive holding company, and {NAME} can keep its books. Dividends in and out, buying and selling Norwegian shareholdings, listed shares and equity funds held with a broker, a bank loan repaid in instalments, loans to and from other companies, an increase in share capital, and loans from you to the company all fall within what it does.</p><p>{a(e("download"), "Get started")} · {a(e("how"), "See how a year goes")}</p></div>
  <div><h3>One “yes” or more from question two onwards</h3><p>Then the best advice is to use an accountant this year, and {NAME} will tell you the same, because it stops rather than guesses. If you have already begun, <code>ekorn review</code> (<code>gjennomgang</code>) makes a file with what the accountant needs to take over.</p><p>{a(e("needacc"), "When you should use an accountant")}</p></div>
</div>
<section class="more">
  <h2>Why the rules are so strict</h2>
  {facts([
      ("A short list can be checked", f"{NAME} books only the events on a fixed list, and the list does not change as you go. Because it is short, every figure in the accounts can be checked against it. {ge('bokforingsmodellen', 'See the whole list')}."),
      ("It stops rather than guesses", "Whatever does not fit, you are told about. An answer that cannot be right is not saved, and if the balance does not agree with the bank’s, the year is not booked."),
      ("You do not lose your work", "If the guide stops, your answers stay saved, and you can give the review file to an accountant who takes over."),
  ])}
</section>""" + closing("en")


# ---- The app in pictures ------------------------------------------------------

META[("en", "app")] = (f"How to use {NAME}: the app in pictures, step by step",
                       "Screenshots from the Mac app, from the overview of the year to the questions and the supporting documents, with the commands that do the same in the terminal.",
                       "The app in pictures")


def app():
    def step(n, name, title, text, pic, alt):
        return (f'<li id="{name}"><div class="guide-text"><h2><span>{n}</span>{title}</h2>{"".join(f"<p>{x}</p>" for x in text)}</div>{shot(pic, alt)}</li>')
    steps = [
        ("year-card", "The year card shows where you stand", ["Each financial year has a card of its own in the app. Green dots are steps that are done, and the button for the next step is blue. The deadlines are on the left, with the number of days left before each.",
                                                             "In the terminal you type <code>ekorn</code>."], "app", "The app’s main window with the year card for 2025, a button for each step and the deadlines on the left"),
        ("the-guide", "The guide asks about one thing at a time", ["The <b>Open the guide</b> button takes you through the year line by line. The guide asks only about what it cannot decide for itself, and under each choice it says what that choice does to the accounts. Choices that stop the year are marked.",
                                                                  "In the terminal you type <code>ekorn guide 2025 --bank statement.csv</code> (<code>foer</code>)."], "veiviser", "The guide asks what a payment of 20 000 kr from the owner was"),
        ("finished", "You see the figures before anything is written", ["When every question has been answered, you see the profit and loss account, the balance sheet and the tax. The accounts are written only when you confirm, and they are then checked against the fixed rules the app books by. The picture shows the figures just after that.",
                                                                       "To change an answer, press <code>a</code> in the terminal or type <code>ekorn guide 2025 --angre &lt;id&gt;</code>."], "veiviser-ferdig", "The guide once the accounts have been written, with the year’s key figures"),
        ("documents", "The supporting documents the year needs", ["Under <b>Supporting documents</b> you see which documentation the year needs, worked out from what has been booked, and which of it is required and which only recommended. A file you attach is copied into the folder and given a checksum.",
                                                                 "In the terminal you type <code>ekorn receipts 2025</code> (<code>bilag</code>) to see the list, and <code>ekorn receipts 2025 3 protokoll.pdf</code> to attach a file."], "bilag", "The list of supporting documents the year needs, showing what is attached and what is missing"),
    ]
    index = "".join(f'<li><a href="#{n}">{t}</a></li>' for n, t, *_ in steps)
    cmds = [
        ("<code>ekorn</code>", "Shows where each year stands, what the next step is, and the deadlines."),
        ("<code>ekorn start</code>", "Makes a template of <code>selskap.yaml</code>, the file with the company’s fixed details, in a new folder."),
        ("<code>ekorn guide &lt;year&gt; --bank &lt;file&gt;</code> (<code>foer</code>)", "Starts the guide, which books the year from the bank file."),
        ("<code>ekorn check &lt;year&gt;</code> (<code>sjekk</code>)", "Checks the accounts again and writes the specifications and the SAF-T file."),
        ("<code>ekorn receipts &lt;year&gt;</code> (<code>bilag</code>)", "Shows which supporting documents the year needs, and which have been attached."),
        ("<code>ekorn review &lt;year&gt; --til &lt;file&gt;</code> (<code>gjennomgang</code>)", "Makes the complete overview for your accountant."),
        ("<code>ekorn minutes &lt;year&gt;</code> (<code>protokoll</code>)", "Writes the minutes of the general meeting."),
        ("<code>ekorn config &lt;year&gt;</code>", "Makes the figures the submission is built on, and asks you for the tax value of the shares (formuesverdien)."),
        ("<code>ekorn innsending &lt;year&gt;</code>", "Makes the files for the authorities, without sending anything."),
        ("<code>ekorn maskinporten nokkel</code> · <code>ekorn maskinporten test</code>", "Makes the key the app logs in to the authorities with (you do this once), and tries the log-in without sending anything."),
        ("<code>ekorn send &lt;year&gt; aksjonaerregister|aarsregnskap|skattemelding</code>", "Sends to the authorities, but shows you first what will be sent and asks you."),
        ("<code>ekorn lock &lt;year&gt;</code> (<code>laas</code>)", "Locks the year once everything has been submitted. The lock cannot be undone."),
        ("<code>ekorn ny-nokkel</code> · <code>ekorn lager</code>", "Makes the encryption key (once) and manages the storage places: you add places, make the copies and run the annual check."),
        ("<code>ekorn lager sikre &lt;year&gt;</code> · <code>ekorn lager kontroller</code>", "Makes encrypted copies of the locked year, and runs the annual check of them."),
        ("<code>ekorn kontroller</code>", "Recalculates every lock, so that you can see whether a locked year has been changed."),
        ("<code>ekorn logg [&lt;year&gt;]</code>", "Shows what has been done, checked and written."),
    ]
    return page_head(f"How to use {NAME}", "Here are four screenshots of the app, and the commands that do the same in the terminal. The app and the terminal read the same files, so you can move between them whenever you like.", "download", "A squirrel at a laptop with an arrow pointing down on the screen and a box beside it") + f"""
<section class="guide-index"><ol>{index}</ol><p class="fine guide-note">The pictures were taken in the Mac app, with made-up companies. The apps for Windows and Linux have the same screens and do the same things.</p></section>
<ol class="guide">{"".join(step(i + 1, *s) for i, s in enumerate(steps))}</ol>
<section class="more"><h2>All the commands</h2><div>{table(["Command", "What it does"], cmds)}<p class="fine table-note"><code>ekorn help</code> (<code>hjelp</code>) lists every command with its options. With <code>--mappe &lt;folder&gt;</code> the app works in a folder other than the one you are in.</p></div></section>""" + closing("en")


# ---- Situations -----------------------------------------------------------------

META[("en", "uses")] = (f"What brought you here? The situations {NAME} helps with",
                        "From the first year and a looming deadline to dividends and money between you and the company: find the page for your situation.",
                        "What brought you here?")


def uses():
    items = [
        ("Your holding company’s first year", "You have set up the company and are not quite sure what it asks of you.", a(e("first"), "The first year")),
        ("Do I need an accountant?", "You wonder whether twenty lines at the bank a year really call for an accountant.", a(e("needacc"), "Accountant or not")),
        ("The deadline is close", "A deadline is a few weeks away, or it has already passed.", a(e("deadline"), "When the deadline is close")),
        ("The company has received a dividend", "Money has come in from a company you own shares in, and you wonder what it means for tax.", a(e("received"), "Dividend received")),
        ("Money between you and the company", "You have put money in or taken some out, and do not know what to book it as.", a(e("loan"), "Money between you and the company")),
        ("Paying yourself a dividend", "You want to take money out, and to do it lawfully.", a(e("payout"), "Dividend to the owner")),
        ("Having an accountant look it over", "You have done the year yourself and want a professional to check it.", a(e("review"), "The review file")),
        ("You are the accountant", "A client has sent you a review file and a link to this site.", a(e("accountant"), "For accountants")),
    ]
    wrong = [
        ("Operating companies", "If the company has employees, sales, invoices or VAT, you need an ordinary accounting program or an accountant.", ""),
        ("Loans to the owner, or an overdraft facility", "Loans from the company to you, and debt to the bank that has no repayment plan, cannot be booked in {N}.", ""),
        ("When a fee is already running", f"Before you can send from {NAME} for the first time, the company must be set up with Maskinporten, and the approvals there can take time. If a fee is already running, use the quickest route that actually delivers today. {a(e('deadline'), 'Have you had a letter?')}", ""),
        ("When you want someone to hold responsible", "An accountant carries professional responsibility for their work, and a free tool does not.", ""),
    ]
    return page_head("What brought you here?", "Nobody keeps accounts for pleasure. Something has always happened, or a deadline is drawing near, and here you will find a page for each of those situations.", "filings", "The squirrel at a desk with three envelopes, two of them ticked, and a calendar on the wall") + f"""
<section class="more wide"><h2>Find your situation</h2>{cards(items)}</section>
<section class="more wide"><h2>When {NAME} is the wrong tool</h2>{cards(wrong, "cards four")}{more_link("check", "Check whether the company fits")}</section>""" + closing("en")


# ---- Why ------------------------------------------------------------------------

META[("en", "why")] = (f"Why {NAME}: what the app is made to help you with",
                       "{N} is made so that you file before the deadline, do not pay a great deal for twenty bank lines, understand what you sign and keep your wealth with you.",
                       f"Why {NAME}")


def why():
    jobs = [
        ("When the deadline is two weeks away", "I want to turn what I have, which is the bank statement, into what the authorities want, so that I am not charged a fee.", a(e("deadline"), "The deadline is close")),
        ("When the company has hardly any transactions", "I want the work and the price to match, so that I am not paying a subscription for a company that is asleep.", a(e("alt"), f"{NAME} and the alternatives")),
        ("When I have moved money between myself and the company", "I want to know what my choices are and what each of them means, so that I do not do something unlawful or taxable by accident.", a(e("loan"), "Money between you and the company")),
        ("When I want to take money out", "I want to know whether the last approved balance sheet leaves room for it, so that the resolution is lawful.", a(e("payout"), "Paying yourself a dividend")),
        ("When the year is done", "I want the accounts, the supporting documents and the minutes in one place, so that I can produce them if anyone asks.", ge("lasing-og-oppbevaring", "Locking and keeping the year")),
        ("When I sign as the board", "I want to know why each figure is what it is, so that I am not signing blind.", a(e("review"), "The review file")),
        ("When it is my own wealth", "I want the accounts and my national identity number to stay with me.", a(e("private"), "Privacy")),
        ("When something is beyond what the tool can do", "I want to be told so, instead of being left to guess.", a(e("limits"), "Limits and responsibility")),
    ]
    return page_head(f"Why {NAME}", "The holding company is not your job. You think about it four times a year, and each time it is because a deadline is near.", "home", "The squirrel at the desk with a laptop and a checklist") + f"""
{job("“The company owns a few shares and has a bank account. I want it filed, correctly, without it costing more than it is worth.”")}
<section class="more wide"><h2>What you need help with</h2>{rows(jobs)}</section>
<section class="more"><h2>Three things {NAME} promises</h2>{facts([
    ("It asks only what only you can know", "It books bank fees, interest and dividends from the companies you own by itself. You answer the rest, and under each choice it says what that choice does to the accounts."),
    ("It does not guess", "If something does not fit the fixed list of events the app can book, it stops and says why. An answer that cannot be right is not saved."),
    ("It keeps everything with you", NET_EN),
])}</section>
<section class="more"><h2>And three things it does not promise</h2><div>{limits_line("en")}</div></section>""" + closing("en")


# ---- Questions ------------------------------------------------------------------

META[("en", "faq")] = (f"Questions about {NAME}: submitting, AI, privacy and responsibility",
                       f"Short answers to what people ask first: whether {NAME} submits by itself, whether you need AI, where the figures are kept and what happens if the project stops.",
                       f"Questions about {NAME}")


def faq():
    qa = [
        (f"Does {NAME} submit to Skatteetaten and Brønnøysund?", f"Yes, from the terminal (<code>ekorn send</code>) and from the window (“Submit”), to the Tax Administration (Skatteetaten) and the Brønnøysund Register Centre (Brønnøysundregistrene). Before the first submission the company must be set up with Maskinporten, the government service that lets a program log in to the authorities, and you do that once. Send to the test environment the first time. When you submit for real, you see exactly what is being sent, and you confirm by typing in the company’s organisation number. You then sign the annual accounts in Altinn with BankID. {a(e('send'), 'How to submit')}."),
        ("Is this an accountant?", f"No, {NAME} is a tool. What the app produces must be checked before you submit it, and the responsibility for what is sent is yours. Have an accountant look over the first year."),
        ("Do I need an AI or a subscription?", "No. The app asks the questions and does the arithmetic itself, and no language model keeps the books. If you would like someone to ask along the way, an AI assistant can walk you through the guide or look over a finished year, but it never answers on your behalf."),
        ("What does it cost?", f"Nothing. {NAME} is free and open source under the MIT licence, and there is no paid version."),
        ("Which companies is it for?", f"Passive holding companies: companies that own shares in other companies and otherwise have only bank charges and bank interest, and that may receive and pay out dividends. {a(e('check'), 'Check whether yours fits')}."),
        ("What about Mac and Windows?", f"Each has an app of its own, with a window. The Mac app needs macOS 14 or later, and the Windows app runs on Windows 10 and 11. They read the same files as the Linux app and the terminal program, so the folder with the books can move between computers without anything changing. Because the apps are not signed with Apple or Microsoft, the computer asks whether you trust them the first time you open them, and {a(e('download'), 'Get started')} shows what to click."),
        ("Where are my figures kept?", f"{NET_EN} {a(e('private'), 'Privacy')}."),
        ("Where are the copies kept?", f"In at least three storage places of your choosing. They can be folders (a USB disk, a NAS, or a folder that Jottacloud keeps in sync), S3 storage with a provider in Norway, or a friend’s storage place, which you join with an invitation code. The copies are encrypted with your key, so the storage place sees only encrypted files. If you have a machine in Norway, you can {a(e('storage'), 'run a storage place yourself')}. The app refuses places outside the EEA, the UK and Switzerland. {ge('sikkerhetskopi', 'About the copies')}."),
        ("Which banks does it work with?", "Any bank that lets you download the transactions as a CSV file. The app reads files that use commas or semicolons, Norwegian dates and amounts, and either a single amount column or separate columns for money in and money out. If it does not recognise the columns, it tells you which ones it found."),
        ("How do I know it is right?", f"{NAME} books only the events on a short, fixed list, and every figure is checked against that list before anything is written. The files for the authorities are checked against the schemas published by Skatteetaten and Brønnøysundregistrene, and the tests compare them with reference files for the same figures. None of this replaces a person who knows accounting looking it over."),
        ("What if something in the year does not fit?", "Then the guide stops and says why. Your answers are saved, and <code>ekorn review</code> (<code>gjennomgang</code>) makes what an accountant needs to keep the books for the year."),
        ("What if I find a mistake after the year is locked?", f"A locked year is never changed. The mistake is corrected in the year that is still open, but the guide cannot book that correction yet, so take it to an accountant. If the mistake affects something that has been submitted, what was filed has to be corrected as well. {ge('lasing-og-oppbevaring', 'Locking and keeping the year')}."),
        ("What if the project stops?", "Your year is a folder of files you can read without the app: the accounts and the minutes as text, the supporting documents as they were, and the general ledger as SAF-T, a standard format that other systems can read. Nothing is locked inside the app."),
        ("Who makes it?", f"{NAME} is a Norwegian open-source project, and the work is done in the open on {a(REPO, 'GitHub')}. It builds on ideas and code from {a(UPSTREAM, 'olefredrik/Bodil')}. Bug reports and ideas are gratefully received there. {a(e('credits'), 'Credits')}."),
    ]
    return page_head("Questions and answers", "Here are the answers to what people usually want to know before they start using the app.", "accountant", "The squirrel and an owl in glasses at the desk, the owl holding a checklist") + faq_block(qa) + closing("en")


# ---- Submitting -----------------------------------------------------------------

META[("en", "send")] = (f"Submitting from {NAME}: the shareholder register return, the annual accounts and the tax return",
                        f"{NAME} sends the three filings for you, from the terminal or the window. What you do in Altinn, and how to set up Maskinporten.",
                        "Submit from the app")


def send():
    return page_head("Submit from the app", f"{NAME} sends the shareholder register return (aksjonærregisteroppgaven), the annual accounts (årsregnskapet) and the tax return (skattemeldingen) for you, either from the terminal or with “Submit” in the window, and you see exactly what is being sent before anything goes. Before the first time, the company must be set up with Maskinporten, the government’s log-in service for programs, and you should do that well before the deadline.", "filings", "The squirrel at a desk with three envelopes, two of them ticked") + f"""
<section class="more"><h2>How to send</h2>{facts([
    ("From the terminal", "Type <code>ekorn send 2025 aksjonaerregister</code>, <code>ekorn send 2025 aarsregnskap</code> or <code>ekorn send 2025 skattemelding</code>."),
    ("From the window", "Press “Submit” on the year card. There you get one row for each filing, showing how far it has got."),
    ("You see what is being sent", "The recipient, the files and each step are shown, and nothing goes until you have confirmed. Every attempt is written to the log, the failed ones too, but without tokens (the log-in keys), the contents of files or national identity numbers. The receipt is saved in the year’s folder."),
])}</section>
<section class="more"><h2>First to the test environment, then for real</h2>{facts([
    ("The test environment", "The authorities have a test environment with made-up companies and people, where nothing you send has any consequences. Try it there first, and confirm by typing <code>send</code>. Never use a real national identity number in the test environment."),
    ("The real submission", "The real submission opens only once certain conditions are met. The year must have been checked without discrepancies and must not be locked, the minutes and the required supporting documents must be in place, and <code>selskap.yaml</code> must not contain example data. The app says plainly that this is the real submission and cannot be taken back, and you confirm by typing in the company’s organisation number."),
    ("Why the test environment comes first", "Your company has its own set-up at Maskinporten and Altinn, and a mistake there only shows itself when something is sent. So send to the test environment the first time, and you will see that the files are accepted before anything goes for real. The test environment has a client of its own and uses made-up companies, so it does not show that the set-up for your own company is right."),
])}</section>
<section class="more"><h2>The last step is yours</h2>{facts([
    ("The shareholder register return", "{N} sends and confirms this on its own, and the return has been filed once Skatteetaten has accepted the confirmation."),
    ("The annual accounts", "{N} puts them ready in Altinn, and they have been filed once you have signed them there with BankID."),
    ("The tax return", "{N} fetches the pre-filled tax return, has it checked by Skatteetaten and puts it ready in Altinn. It has been filed once you have pressed “Send inn” there with BankID."),
    ("If no answer comes from the authorities", "If no reply comes to the last step, the submission may still have arrived. {N} then tells you that it is uncertain and asks you to look in your Altinn inbox, and you tell it what you found (<code>--funnet</code> for found, <code>--ikke-funnet</code> for not found). While it is uncertain, the annual accounts are not sent again, so that you do not end up with two to sign."),
])}</section>
<section class="more"><h2>The one-off set-up with Maskinporten</h2><div>
<p>The authorities let no program in unless the company has given it a key. The arrangement is called Maskinporten and is run by the Norwegian Digitalisation Agency (Digitaliseringsdirektoratet, Digdir).</p>
<ul>
<li><strong>A client</strong>, which is a registration of the program, in Digdir’s self-service portal. It must be made by someone who can log in on the company’s behalf, and the company must first have accepted Digdir’s terms of use. The test environment has a self-service portal of its own.</li>
<li><strong>Permissions on the client</strong>, which decide what the program may send. For the shareholder register return, Skatteetaten must give the company access before the permission can be chosen.</li>
<li><strong>A system user in Altinn</strong>, approved for the company, which the tax return needs. You set this up yourself in Altinn, because {NAME} cannot do it for you.</li>
<li><strong>The key</strong>, which {NAME} makes for you with <code>ekorn maskinporten nokkel</code>. <code>ekorn maskinporten test</code> then tries the log-in without sending anything.</li>
</ul>
<p><strong>How long it takes:</strong> the key and the test are done in a few minutes. The rest waits on others, namely the terms of use at Digdir, the access from Skatteetaten and the system user in Altinn, and how long it takes depends on when the approvals arrive. So start well before the deadline. If the set-up is not ready in time, you can file the annual accounts yourself in Altinn that year. The tax return and the shareholder register return can only be sent from accounting software, so an accountant would have to file those two for you.</p>
<p>The whole set-up is described step by step in {a(DOCS + "maskinporten.en.md", "the set-up guide")}.</p>
</div></section>
<section class="more"><h2>After you have sent</h2>{facts([
    ("Keep the receipts", "{N} saves its own receipt in the year’s folder. Attach the confirmations from Altinn and Skatteetaten as well before you lock the year."),
    ("Lock the year", f"<code>ekorn lock</code> (<code>laas</code>) locks the year with checksums, so that any later change shows. The lock cannot be undone, so the app asks you first. {ge('lasing-og-oppbevaring', 'About locking')}."),
    ("Make the copies", f"<code>ekorn lager sikre</code>, or “Make the copy” under “Storage” in the window, puts an encrypted copy of the whole year, the supporting documents and the bank file included, in your storage places. {ge('sikkerhetskopi', 'About the copies')}."),
])}</section>
<section class="more"><h2>What you should know</h2><div>
<p>Two things must still be done outside {NAME}, and you do both in Altinn: complaining about a tax assessment made at Skatteetaten’s discretion, and setting up the system user. Signing the annual accounts and pressing “Send inn” for the tax return you always do yourself, in Altinn with BankID, because no program can do it for you.</p>
{limits_line("en")}</div></section>""" + closing("en")


# ---- Run a storage place ----------------------------------------------------------

META[("en", "storage")] = (f"Run a storage place for {NAME}: how to set up a server",
                           f"If you have a machine in Norway, other people who use {NAME} can keep their encrypted copies with you. How to set up the server and its backup.",
                           "Run a storage place")


def storage():
    drift = a(DOCS + "lager-drift.md", "docs/lager-drift.md (in Norwegian)")
    return page_head("Run a storage place", f"If you have a machine in Norway, other people who use {NAME} can keep the encrypted copies of their accounts with you. A single script does the whole set-up, and you cannot read what people store.", "lock", "The squirrel by a locked box, with nuts stacked on the shelves behind") + f"""
{job("“I have a server that runs all the time anyway. Could it be of use to more people than me?”")}
<section class="more"><h2>The more storage places, the safer for everyone</h2><div>
<p>Accounts must be kept for five years, and {NAME} puts an encrypted copy of each locked year in storage places the owner chooses. Forrådet (“the larder”), {NAME}’s own storage place, takes its own backup, but nobody should depend on a single person running a storage place. That is why {NAME} always asks for a copy somewhere else as well.</p>
<p>If there are several storage places, run by different people, each owner can choose a couple of them. Then it does not matter if one closes, is gone for a week or loses a disk, because the copy is with the others as well. Every new storage place makes it easier for everyone to spread their copies.</p>
<p>Running one costs little. A year of a holding company fills a few megabytes, so even the smallest rented servers last a long time.</p>
</div></section>
<section class="more"><h2>What you take on</h2>{facts([
    ("The machine is in Norway", "Then the people who use your place need not tell the tax office that their accounts are kept abroad (bokføringsforskriften § 7-5, the Bookkeeping Regulations)."),
    ("It answers most of the time", f"{NAME} copes with a storage place being away for a while, and tells the owner when the copies are checked each year."),
    ("You delete nothing", f"{NAME} never deletes a copy until five years have passed since the end of the financial year, and never deletes anyone else’s space."),
    ("You give fair warning if you stop", "The people who use the place then have time to add another."),
    ("You cannot read anything", "The copies are encrypted on the owner’s computer before they are sent. What you see is encrypted files, and which space was written to, and when."),
])}</section>
<section class="more"><h2>What you need</h2>{facts([
    ("A machine in Norway with Docker", "It can be a small rented server with a Norwegian provider, or a machine at home that can be reached from outside. Ports 80 and 443 must be open."),
    ("Two names that point to the machine", "One that people use, and one that only you use, for example <code>s3.dittdomene.no</code> and <code>admin.dittdomene.no</code>."),
    ("Somewhere for the backup", "It can be another disk, or another machine you reach with ssh, but it should not stand beside the server."),
    ("The programs", f"You need <code>git</code>, <code>openssl</code> and <code>rsync</code>, and preferably GitHub’s <code>gh</code>, which the script uses to check {NAME} before it puts the program to work. The script fetches the rest itself."),
])}</section>
<section class="more"><h2>How to set it up</h2><div>
<p><strong>1. Fetch the files</strong> to the machine, and go to the folder with the set-up.</p>
<pre {PRE}><code>git clone {REPO} && cd ekorn/deploy/lager</code></pre>
<p><strong>2. The <code>ekorn</code> program for Linux.</strong> The script fetches the release of {NAME} it belongs to, and uses it only once <code>gh attestation verify</code> confirms that the file was built by {NAME} from that release. If the machine has no <code>gh</code>, you check the file on your own computer and give the script its checksum as <code>EKORN_SHA256</code>. If you have built the program yourself ({a(e("download"), "Get started")}), put <code>target/release/ekorn</code> in the folder and that is what runs.</p>
<p><strong>3. Run the set-up.</strong> Everything goes on one line: the addresses, how much of the disk the storage may use, the name people see, who runs the place and how you can be reached, and the space each company gets, in MB. <code>KOPI_TIL</code> is where the backup is to be kept.</p>
<pre {PRE}><code>sudo KOPI_TIL=bruker@annen-maskin:ekorn-lager \\
  ./sett-opp.sh s3.dittdomene.no admin.dittdomene.no 100G \\
  aapent "Hos Ola" "Ola, ola@example.no" 200</code></pre>
<p>The script runs as root. It makes the secrets, starts the storage with https, takes the first backup and sets up a new one every night. You can run it again without anything being changed. At the end it prints the addresses and an admin token. The token can create and close spaces but cannot read their keys, and the admin address answers only the machines you have named in <code>ADMIN_TILLAT</code>. Even so, send it to no one.</p>
<p><strong>4. Try it yourself.</strong> Open “Storage” in {NAME}, choose “An invitation” and paste in <code>https://s3.dittdomene.no</code>. {NAME} shows who runs the place and where it is, and tries it at once.</p>
<p><strong>5. Share the address.</strong> Anyone who uses {NAME} can join in the same way. They need no account, and nothing about their company is sent.</p>
<p class="fine">If you want only friends, leave out <code>aapent</code> (“open”) and everything after it. You then make an invitation for each friend in the window, under “Storage” and “Run a storage place for friends…”.</p>
</div></section>
<section class="more"><h2>The server’s own backup</h2>{facts([
    ("A copy every night", "Every night the script <code>kopi.sh</code> copies everything to the place you gave, and writes a line with the time to <code>/var/log/ekorn-lager-kopi.log</code>, even when it fails."),
    ("Users see the date", f"The place states when it last took a backup. {NAME} shows the date when someone adds the place, and the annual check says so if the backup is missing or more than 35 days old."),
    ("Restoring", "On a new machine you run <code>./hent-tilbake.sh</code> with the place where the backup is kept, and then the set-up again with the same addresses."),
    ("Keep it to yourself", "The backup contains the server’s secrets. What people have stored is encrypted already."),
])}</section>
<section class="more"><h2>Limits and logs</h2>{facts([
    ("The space is small", "Each company gets the space you chose, 200 MB unless you give another figure, and that is enough for many years."),
    ("Limits against misuse", "Each address can create three new spaces a day, all addresses together 200 a day, and the server takes 2000 spaces in all. You can change these figures."),
    ("The access log", "The log gets one line per request, with the time, the space and whether it was written or read. The address of whoever asked, and the contents, are never logged."),
    ("The logs do not fill the disk", "Each service keeps at most five log files of 10 MB."),
])}</section>
<section class="more"><h2>If the server is attacked</h2>{facts([
    ("The copies cannot be read", "Every copy is encrypted on the owner’s computer, with a key that never leaves it. Whoever takes over the server sees the file names, which carry the organisation number and the year, and how large the files are, but not what is in them."),
    ("The copies cannot be forged", f"The list of copies is signed with the owner’s key, and {NAME} checks every copy against it. A copy that has been swapped is found out, and {NAME} puts a whole copy back in its place."),
    ("But they can be deleted", "Whoever owns the server can delete or withhold what is stored there. The annual check tells each owner when a copy is missing, and puts it back. Someone who has only this place has the original alone until they add another."),
    ("New tokens", "The sign-up and you each have a token of your own, with only what each needs. If you think one of them has gone astray, run the set-up again with <code>ROTER=1</code>, and the old ones stop working."),
])}</section>
<section class="more"><h2>Before you open it to others</h2><div>
<p>Signing up, invitations, the backup and restoring have been tried against a real storage server. Even so, expect that something may need fixing the first time you run the scripts on a rented server with Docker, so try the whole chain yourself before you share the address, and report what you find on {a(REPO + "/issues", "GitHub")}.</p>
<p>The storage itself is {a("https://garagehq.deuxfleurs.fr", "Garage")}, an open S3 server made for small set-ups. Everything is described in detail in {drift}, including how to shut out someone who leaves.</p>
</div></section>""" + closing("en")


# ---- Privacy --------------------------------------------------------------------

META[("en", "private")] = (f"Accounts on your own computer: what stays with you | {NAME}",
                           "The books live in a folder on your computer, and the app contacts no one until you ask it to. What leaves the computer, and when.",
                           "Everything stays with you")


def private():
    return page_head("Everything stays with you", "Your accounts live in a folder on your own computer. You need no account, and the app contacts no one until you ask it to.", "private", "The squirrel at a laptop with a shield on the screen, the blind drawn and a locked box on the shelf") + f"""
{job("“When it comes to my own wealth, I want the accounts and my national identity number to stay with me.”")}
<section class="entry antler">
  <div class="entry-text">
    <h2>What is kept where</h2>
    <p>The bank file, the accounts, the supporting documents, the minutes and the log are kept in the folder you chose. {NET_EN}</p>
  </div>
  {where_panel()}
</section>
<section class="more"><h2>Your national identity number</h2>{facts([
    ("Only where it has to be", "Your national identity number (fødselsnummer) is in <code>selskap.yaml</code>, in the file with the figures for the submission (<code>&lt;year&gt;/config.yaml</code>) and in the files for the shareholder register, because the shareholder register return (aksjonærregisteroppgaven) requires it."),
    ("Nowhere else", "It is not written in the accounts, the minutes, the log or the review file for your accountant."),
    ("Kept out of git", "If you use git, the <code>.gitignore</code> file from <code>ekorn start</code> keeps the sensitive files, the supporting documents and the bank file out of it."),
    ("Text files are checked", "A text file in which a national identity number from <code>selskap.yaml</code> is written as eleven digits in a row is not accepted as a supporting document. The app cannot read a PDF or an office file in that way, so look those over yourself."),
])}</section>
<section class="more"><h2>When something leaves the computer</h2>{facts([
    ("When you submit from the app", f"The files go straight from your computer to Skatteetaten and Altinn, through Maskinporten. The shareholder register return must have the national identity number, so it is sent there. The Maskinporten key is kept in <code>~/.config/ekorn/</code> and never in the accounts folder. {a(e('send'), 'Submitting')}."),
    ("When someone looks it over", "The review file is made to be shared. It contains the figures in the accounts, but not the national identity number."),
    ("When you make copies", f"Each copy is encrypted with {a('https://age-encryption.org', 'age')} and your key before it leaves the computer. The storage place sees only encrypted files, with the organisation number and the year in the file name. The app refuses places outside the EEA, the UK and Switzerland. {ge('sikkerhetskopi', 'About the copies')}."),
    ("When you look up the company", "The company form can search the open register of the Brønnøysund Register Centre (Brønnøysundregistrene) and fill in the name, the address, the date of incorporation, the share capital and the company’s leader (the chair of the board, or the managing director if there is no chair). The register receives only what you type in the search field. A search of eleven digits is never sent, because it could be a national identity number."),
    ("When you use an open storage place", "{N} asks the place who it is and asks it for a space. The place learns nothing about the company, and you need no account. It sees the address the request came from, and later the encrypted copies."),
    ("When you look up the law", "<code>ekorn law</code> (<code>lov</code>) fetches the text of the law from Lovdata’s open data and puts it in the folder. Lovdata receives a request for the file, but nothing about the company."),
    ("If you use an AI assistant", "The assistant then reads whatever you let it read, and that goes on to the assistant’s provider. The app needs no assistant."),
])}</section>
<section class="more"><h2>The key is your responsibility</h2><div><p>The copies can be read only with the key you make with <code>ekorn ny-nokkel</code>. If you lose both the computer and the key, nobody can read the copies, not even us. Print the recovery sheet (<code>ekorn lager gjenopprettingsark</code>) and keep it somewhere safe, but never with the copies. In the window you can also copy the key to your password manager, and the clipboard is cleared again after a minute. The app also puts a copy in the computer’s own keyring. That saves you if the key file is deleted, but not if you lose the computer.</p>
<p>This site sets no cookies and does no tracking.</p></div></section>""" + closing("en")


# ---- Limits and responsibility ------------------------------------------------------

META[("en", "limits")] = (f"Limits and responsibility: what {NAME} does not do",
                          f"{NAME} is a tool for passive holding companies. It sends only when you have confirmed, and the responsibility for what you file is yours.",
                          "Limits and responsibility")


def limits():
    return page_head("Limits and responsibility", f"Here is what {NAME} does not do, set out as plainly as what it does.") + f"""
<section class="more"><h2>Three things to know first</h2>{facts([
    ("It is not an accountant", "It is a tool for bookkeeping and documents, and neither an accountant, an auditor nor a legal adviser. Nobody carries professional responsibility for what it produces."),
    ("It sends only when you have confirmed", f"The annual accounts (årsregnskapet), the tax return (skattemeldingen) and the shareholder register return (aksjonærregisteroppgaven) are sent from the app once you have seen what will be sent and confirmed it. You complete the annual accounts and the tax return in Altinn with BankID. Submitting is the newest part of the app, so send to the test environment the first time. {a(e('send'), 'Submitting')}."),
    ("Passive holding companies only", f"Employees, sales, VAT, an overdraft facility, loans to the owner and assets other than shares, units in Norwegian equity funds, loans to other companies and money in the bank are all outside what it can book. {a(e('check'), 'Check whether the company fits')}."),
])}</section>
<section class="more"><h2>The responsibility is yours</h2><div>
<p><strong>All use is at your own risk.</strong> You alone carry the full responsibility for what you submit to the authorities being correct and complete. The tool can be wrong. A transaction may be booked wrongly, the fixed rules the app books by may suit your particular company poorly, or a rule may have changed.</p>
<ul>
<li><strong>Check every figure and document</strong> before you submit anything.</li>
<li><strong>Have an accountant or an auditor look over the first year</strong>, the tax calculation in particular. You then have a checked template for the years that follow.</li>
<li><strong>Make sure the company really does fall within what the app can book.</strong></li>
<li><strong>It is you who answers</strong> to Skatteetaten, Brønnøysundregistrene and anyone else, and not the tool.</li>
</ul></div></section>
<section class="more"><h2>What the app does not do yet</h2><div>{status_table()}
<ul style="margin-top:1.4rem">
<li>It does not send a complaint about a tax assessment that Skatteetaten has made at its own discretion. You file that complaint yourself in Altinn.</li>
<li>The note on shares, which is required when the company owns “other shares”, is a short standard note with cost price and book value. You cannot write more than that in it from the app.</li>
<li>It does not set up the system user in Altinn that the tax return needs. You do that yourself in Altinn.</li>
<li>Submitting has been tried against recorded replies from the authorities’ services, but no one has yet made a real filing with it. The first submission should therefore go to the test environment, so that you see the files are accepted before you send for real.</li>
<li>The logic behind the buttons in the window is covered by automated tests, but the buttons themselves are not. If the window behaves oddly, you can do the same thing in the terminal.</li>
</ul></div></section>
<section class="more"><h2>What is not settled yet</h2><div>
<p>Bokføringsloven (the Bookkeeping Act) has been amended with effect from 2027 and 2030. From 2030 the bookkeeping must be done in an electronic accounting system, and it is not settled whether a folder of text files, fixed bookkeeping rules and a lock meet that definition. You must settle that with an accountant before the 2030 financial year. {ge("saf-t", "More on the changes to the law")}.</p>
<p>The lock makes it visible, and provable, if anything has been changed, but it does not stop you deleting both the folder and the copies.</p></div></section>
<section class="more"><h2>About the guide on this site</h2><div>
<p>{a(e("guide"), "The bookkeeping guide")} explains the rules as the project has understood them, and the paragraphs it refers to were looked up in Lovdata’s open data on {LOOKED_UP_EN}. The guide is not advice, and laws change. Where the guide says “check with an accountant”, it means it.</p>
<p>The tool is provided “as is”, without warranty of any kind. {a(e("terms"), "Terms")}.</p></div></section>""" + closing("en")


# ---- Credits --------------------------------------------------------------------

META[("en", "credits")] = (f"Credits: the projects {NAME} builds on",
                           f"{NAME} builds on ideas and MIT-licensed code from olefredrik/Bodil, and on open data and schemas from Lovdata, Skatteetaten and Brønnøysundregistrene.",
                           "Credits")


def credits():
    projects = [
        (a(UPSTREAM, "olefredrik/Bodil"), "Ole Fredrik Lie", "The original bookkeeping template for passive holding companies, with the fixed bookkeeping rules, the workflow and the documentation that this project grew out of", "MIT"),
        (a(WENCHE, "Wenche"), "Ole Fredrik Lie", "Submission to the authorities. The code that produces the annual accounts (RR-0002), the shareholder register return (RF-1086), the tax calculation, the business specification (næringsspesifikasjonen) and the tax return was translated from it into Rust", "MIT"),
    ]
    data = [
        ("Schemas and code lists for the tax return, RF-1086 and SAF-T", "Skatteetaten", "The files the app produces are checked against them", "Apache 2.0 (the tax return), see <code>LISENSER/</code>"),
        (a("https://lovdata.no", "Lovdata’s open data"), "Lovdata", "The texts of the laws the guide refers to", "Open data"),
        (a("https://age-encryption.org", "age"), "Filippo Valsorda and others", "Encrypting the backup", "See the project"),
        ("Schibsted Grotesk", "Schibsted", "The typeface on this site", "SIL Open Font License"),
        ("Rust, GTK 4 and libadwaita", "The projects behind them", "The language and the interface the app is built with", "See each project"),
    ]
    return page_head("Credits", f"{NAME} is a project of its own, but it stands on the shoulders of two others, and that should be plain to see.") + f"""
<section class="more wide"><h2>The projects it builds on</h2>{table(["Project", "By", "What it has given", "Licence"], projects)}
<p class="fine table-note">Both are released under the MIT licence. The licence text for the code ported from Wenche is in {a(REPO + "/tree/main/LISENSER", "LISENSER/")} in the source code, and the copyright in the original work is stated in {a(REPO + "/blob/main/LICENSE", "LICENSE")}.</p></section>
<section class="more"><h2>What is new here</h2>{facts([
    ("An app that needs no AI", "The original template kept the books through an AI assistant. Here a guide asks the questions, and fixed rules written in Rust do the arithmetic."),
    ("Every figure checked", "Every figure is checked against the fixed bookkeeping rules, and the files are checked against the authorities’ schemas."),
    ("Supporting documents, a log, a lock and an encrypted copy", "Everything you need to be able to produce the year five years later."),
])}</section>
<section class="more wide"><h2>Data, schemas and tools</h2>{table(["What", "By", "Used for", "Licence"], data)}</section>
<section class="more"><h2>The drawings</h2><div><p>The squirrel and the rooms were made for this project with an image generator, in the same style and colours as the sister project <a href="https://github.com/mmichelli/elg">Elg</a>. The site’s layout and style sheet come from there too.</p></div></section>""" + closing("en")


# ---- Terms ----------------------------------------------------------------------

META[("en", "terms")] = (f"Terms | {NAME}", f"The terms for {NAME} in plain words: the MIT licence, the absence of any warranty, your responsibility for what you file, and what happens to your data.", "Terms")


def terms():
    return page_head("Terms", "Here are the terms explained in plain words, but it is the licence text itself that applies.") + f"""
<section class="more"><h2>The licence</h2><div><p>{NAME} is released under the {a(REPO + "/blob/main/LICENSE", "MIT licence")}. You are free to use, change and share the code. The code taken from Wenche, and the schemas from Skatteetaten, have licences of their own in {a(REPO + "/tree/main/LISENSER", "LISENSER/")}.</p></div></section>
<section class="more"><h2>No warranty</h2><div><p>The software is provided “as is”, without warranty of any kind and without liability for the outcome of its use. That applies to the texts on this site as well: the guide is not accounting, tax or legal advice.</p></div></section>
<section class="more"><h2>Your responsibility</h2><div><p>You are responsible for your company’s accounts and for what you submit to the authorities, so check everything before you submit it. {a(e("limits"), "Limits and responsibility")}.</p></div></section>
<section class="more"><h2>Your data</h2><div><p>The app stores everything in the folder you choose, and contacts no one until you ask it to, which is when you look the company up in Brønnøysundregistrene, fetch transactions from the bank Folio, submit, make copies in your storage places or fetch the text of a law, and when you have asked it to keep the working copy up to date. We have no service, no account and no copy of anything at all. {a(e("private"), "Privacy")}.</p></div></section>
<section class="more"><h2>Other services</h2><div><p>Maskinporten, Altinn, Skatteetaten, Brønnøysundregistrene, Lovdata, the storage places you choose, your bank and any AI assistant you use are services run by others, with terms of their own.</p></div></section>""" + closing("en")


# ---- The alternatives -------------------------------------------------------------

META[("en", "alt")] = (f"{NAME} and the alternatives: an accountant, accounting software or doing it yourself",
                       f"An honest comparison of an accountant, ordinary accounting software, online services for holding companies and {NAME}, and what each suits best.",
                       f"{NAME} and the alternatives")


def alt():
    head = ["What you want done", NAME, "Online service for holding companies", "Ordinary accounting software", "Accountant"]
    body = [
        ("Get the three filings delivered", "Makes the files, counts down to the deadlines and submits, after a one-off set-up with Maskinporten", "One product that also submits", "Submits by itself", "Does it all for you"),
        ("Avoid learning bookkeeping", "Asks in plain words and books by fixed rules", "Varies from service to service", "You must know yourself which account to use", "Does it for you"),
        ("Be confident it is right", "Checks every figure, stops rather than guesses and makes a file for review, but nobody carries professional responsibility", "Depends on the service", "Mature programs with customer support", "Carries professional responsibility"),
        ("Pay in proportion to the work", "Free, with no subscription", "Often free, or a charge per filing", "An ongoing subscription", "A fee"),
        ("Keep the figures with you", "Local and with no account, with encrypted copies where you choose", "In the cloud", "In the cloud", "With the accountant"),
        ("Use it today, without building anything", "Yes, with ready-made downloads for Mac, Windows and Linux", "Yes", "Yes", "Yes"),
    ]
    return page_head(f"{NAME} and the alternatives", "You have four routes to choose from, and each of them can be the right one. This page tries to say when.", "guide", "The squirrel reading an open book, with a pile of books and a small owl beside it") + f"""
<section class="more wide"><h2>Which is best at what</h2>{table(head, body)}
<p class="fine table-note">Other providers’ prices change, so you will find them with each provider. The table compares kinds of solution, not individual products.</p></section>
<section class="more"><h2>Choose something else when</h2>{facts([
    ("You want one button that files", f"Then a product that submits without any set-up of its own is simpler. {NAME} needs a one-off set-up with Maskinporten, and you must sign in Altinn."),
    ("A fee is already running", "Use the route that delivers today, and try something new next year, preferably in February."),
    ("The year is not an ordinary year", "If the company has sold an unlisted shareholding in a foreign company, reduced its share capital or lent money to you, you should use an accountant."),
    ("You want someone to hold responsible", "That is precisely what an accountant sells, and it is worth something."),
])}</section>
<section class="more"><h2>Choose {NAME} when</h2>{facts([
    ("The figures are to stay with you", "You have no account and no provider that can change the price or disappear with your data, and the copies are kept, encrypted, where you choose."),
    ("You want to understand what you sign", "Every choice and every rule is explained, and everything that has been done is recorded in a log you can read."),
    ("You would rather pay for an hour than a year", f"Keep the books yourself, and have an accountant {a(e('review'), 'look over the file')}."),
    ("You want to install it like any other program", "You download the app for Mac, Windows or Linux, and all it needs from you is the file from your online bank and answers to a few questions."),
])}</section>
<section class="more"><h2>Where it comes from</h2><div><p>{a(UPSTREAM, "olefredrik/Bodil")} is the template this project grew out of. {a(e("credits"), "Credits")}.</p></div></section>""" + closing("en")


# ---- For accountants --------------------------------------------------------------

META[("en", "accountant")] = (f"For accountants: what the review file from {NAME} contains",
                              f"A client has kept their holding company’s books with {NAME} and asked you to look them over. What the tool does, what the file holds and what to check closely.",
                              "For accountants")


def accountant():
    return page_head("For accountants", f"A client has kept their holding company’s books with {NAME} and asked you to look them over. Here is what you have been sent, and what the tool does not do.", "accountant", "An owl in glasses holding a checklist, with the squirrel at the desk beside it") + f"""
<section class="more"><h2>The tool in brief</h2>{facts([
    ("A locked bookkeeping model", f"The accounts are kept from the bank’s CSV file according to a fixed list of events, and there is no free posting. {ge('bokforingsmodellen', 'See the whole model')}."),
    ("The owner answers, the model calculates", "Whatever the model cannot decide for itself, a guide asks the owner. The answers are saved and appear in the file you have received."),
    ("No language model keeps the books", "The figures are calculated by an ordinary program and checked against the model."),
])}</section>
<section class="more"><h2>What the file contains</h2>{facts([
    ("The owner’s answers", "What the owner answered, line by line, and which answers contradict the bank’s text."),
    ("What the rules decided", "Every transaction booked without a question, with the rule that decided it."),
    ("The transactions and the opening balance", "Every line from the bank, and the figures the year opens with."),
    ("The tax calculation", "The whole way from the result, through the participation exemption (fritaksmetoden) with the three per cent rule and losses carried forward, to tax."),
    ("The supporting documents", "What the year requires, what has been attached, and what is missing."),
    ("The checks", "What was checked, and with what outcome."),
])}<p class="fine" style="grid-column:2">The file contains no national identity numbers.</p></section>
<section class="more"><h2>What to look at most closely</h2><div><ul>
<li><strong>The opening balance and losses carried forward.</strong> In the first year the owner has typed them in.</li>
<li><strong>Payments to the owner.</strong> See whether what the owner called a loan repayment or a declared dividend really was one, and whether the resolution exists.</li>
<li><strong>Payments to the public sector.</strong> The tool deducts every operating cost, but marks tax, fees and fines for you, because they are not always deductible.</li>
<li><strong>The shareholdings.</strong> They decide the classification in the balance sheet and whether the three per cent rule applies.</li>
<li><strong>The tax value of the shares (formuesverdien).</strong> The owner has given it, from RF-1088.</li>
<li><strong>The notes.</strong> If the annual accounts are sent from {NAME}, the fields the form has, such as the number of full-time equivalents, are filled in. If the company owns “other shares” (andre aksjer), the note on shares is made and sent as an attachment.</li>
</ul></div></section>
<section class="more"><h2>If you find a mistake</h2><div><p>The owner corrects the source, that is, the bank file or the answer, and runs the guide again. The accounts are not to be edited by hand, because the check would catch it. If the year falls outside the model, the tool stops, and the file is then meant as the basis for you to keep the books for the year yourself.</p>
<p>The tool also writes the general ledger as SAF-T Financial, so you can import it into your own system.</p></div></section>""" + closing("en")


PAGES = {"check": check, "app": app, "uses": uses, "why": why, "faq": faq, "send": send, "storage": storage, "private": private, "limits": limits,
         "credits": credits, "terms": terms, "alt": alt, "accountant": accountant}
