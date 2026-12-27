"""The English pages: the front page, how it works, and getting started.  The rest
of the site is Norwegian, because the users are Norwegian company owners and the
rules are Norwegian law.  The voice is docs/sprak.md, «Engelsk stemme»: British,
friendly and crisp, with the glossary's words (the guide, the minutes, supporting
documents, the shareholder register return)."""
from build import DOCS, META, NAME, NET_EN, RELEASES, REPO, a, closing, e, facts, YOUR_SYSTEM, faq_block, ge, limits_line, page_head, phase, scene, shot, table, url


META[("en", "home")] = (f"{NAME}: do the accounts and yearly filings of a Norwegian holding company yourself",
                        "A free, open-source app that keeps a passive Norwegian holding company’s books on your own computer, from its bank transactions, and sends the filings when you say so.",
                        "Your holding company must file three things a year.")

STATUS = [
    ("Doing the books with the guide, attaching supporting documents, the review file for an accountant, the minutes, the files for the authorities, and locking a finished year", "All of this works today, in the terminal program (<code>ekorn</code>) and in the Linux app with a window (<code>ekorn-app</code>)."),
    ("Submitting from the app", "The app can submit the shareholder register return, the annual accounts and the tax return, from the terminal (<code>ekorn send</code>) and from the window (“Submit”). It has been tried against recorded replies from the authorities’ services, but no one has yet made a real filing with it, so send your first filing to the authorities’ test environment before you send one for real. The real submission opens only once you have seen exactly what will be sent and typed the company’s organisation number. Submitting needs a one-off set-up with Maskinporten, the authorities’ log-in for programs. You finish the annual accounts and the tax return yourself in Altinn with BankID."),
    ("Safe copies of finished years", "This works today. The app keeps encrypted copies of every locked year in at least three storage places that you choose, which can be folders, S3-compatible storage in Norway, or a friend’s storage place. It checks the copies once a year and gives you a recovery sheet."),
    ("The note on shares in the annual accounts", "When the company owns shares that the accounts class as “other shares”, the app writes the note about them and sends it with the annual accounts."),
    ("Apps with a window for Mac and Windows", "These are done. The Mac app needs macOS 14 or later, and the Windows app runs on Windows 10 and 11."),
    ("Downloads that are ready to install", "These are on Releases on GitHub from version 1.6.1: an installer for Windows, a disk image for Mac and a package for Linux, each with a signed attestation."),
]


def home():
    return f"""<section class="hero">
  <div class="hero-text">
    <div class="hero-copy">
    <h1>Your holding company must file three things a&nbsp;year.</h1>
      <p class="lede">The shareholder register return (aksjonærregisteroppgaven), the tax return (skattemeldingen) and the annual accounts (årsregnskapet) are all due, even in a year when the bank statement shows twelve fees and a single dividend. {NAME} reads the year’s transactions from a file you download from your online bank, asks you the few questions that only you can answer, keeps the books, and sends the three filings once you have read them and said so.</p>
      <p class="get"><a class="button get-here" href="{url("en", "download")}">Get started</a><span class="fine">{NAME} is free and runs on your own computer, in English or Norwegian.</span></p>
    </div>
    {scene("home", "A squirrel at a desk with a laptop and a checklist, three binders on the shelf and a magpie at the window", eager=True)}
  </div>
</section>

<section class="watch">
  <p class="watch-quote">“My company had seven bank transactions last year, and it still has to keep accounts.”</p>
  <div class="stage wide-demo">{shot("veiviser", "The guide in the app asks what a payment of 20 000 kr from the owner was, with an explanation under each choice", "This is the guide, the part of the app that asks you about the year. It is shown here in Norwegian, in the Mac app, with a made-up company. Under each choice it says what that choice does to the accounts.")}</div>
  <p class="more-link">{a(url("en", "how"), "See how a year goes, step by step")}</p>
</section>

<section class="more">
  <h2>What {NAME} does</h2>
  {facts([
      ("It is made for one kind of company", "{N} is for a passive holding company. That is a Norwegian limited company (AS) that owns shares in other companies and otherwise has little beyond bank fees and bank interest, with perhaps a dividend coming in and another going out."),
      ("It asks you questions in plain words", "The app reads the file of the year’s transactions from your bank and asks, in plain words, about the handful of things it cannot decide for you. Every choice says what it will do to the accounts, and a choice the law does not allow is blocked, with the reason given."),
      ("It never guesses", "The app books each kind of transaction by a short, fixed set of rules, which it does not bend. When something in your year falls outside those rules, it stops and tells you that this is a year for your accountant."),
      ("It sends the filings when you say so", f"Before anything is sent, you see exactly what it is and confirm it. {NAME} then sends the shareholder register return to Skatteetaten, the Norwegian Tax Administration, and that filing is finished. The annual accounts and the tax return go to Altinn, where you complete them yourself with BankID by signing the annual accounts and pressing “Send inn” for the tax return."),
      ("It keeps the finished year safe", "When a year has been filed you lock it, which seals its files against later changes. Encrypted copies of the locked year then go to at least three storage places of your choosing, and the app checks every year that they can still be read."),
      ("Everything stays with you", NET_EN),
  ])}
</section>

<section class="more">
  <h2>What {NAME} is not</h2>
  <div>
  <p>{NAME} is a tool and not an accountant, so responsibility for what is filed stays with you as the company’s board. It covers passive holding companies and nothing else. Submitting is the newest part of the app, so send your first filing to the authorities’ test environment before you send it in earnest. Ask an accountant to review your first year.</p>
  {table(["Part of the app", "Where it stands today"], STATUS, "status")}
  </div>
</section>

<section class="more">
  <h2>English or Norwegian</h2>
  {facts([
      ("The app speaks both languages", "You can choose English under Settings, by running <code>ekorn sprak en</code>, or by setting <code>EKORN_SPRAK=en</code>. If you make no choice, the app follows the language of your computer."),
      ("The filings stay in Norwegian", "The accounts, the minutes of the general meeting, the files for the authorities and the review file for your accountant are always written in Norwegian, because the law and the people who read them both require it. Laws and forms keep their Norwegian names in the app, each with a short explanation."),
  ])}
</section>

<section class="more">
  <h2>Do I need an AI?</h2>
  {facts([
      ("No, the app does the work itself", "The app asks the questions and does the arithmetic itself, and no language model has a hand in the books."),
      ("You may use one if you like", "An AI assistant that can run commands may walk you through the guide’s questions, or read a finished year as a critical reader would. It never answers on your behalf, and it changes nothing."),
  ])}
</section>

<section class="more">
  <h2>Credit</h2>
  <div><p>{NAME} is an independent project. It builds on ideas and MIT-licensed code from <a href="https://github.com/olefredrik/Bodil">olefredrik/Bodil</a>, the original bookkeeping template. {a(e("credits"), "Read the full credits")}.</p></div>
</section>
""" + closing("en")


META[("en", "how")] = (f"How {NAME} works: a holding company’s year, from bank transactions to filed accounts",
                       "Seven steps take a passive Norwegian holding company from the year’s bank transactions to filed, sealed accounts. What you do at each step, and what the app does.",
                       "A holding company’s year, in seven steps")


def how():
    return page_head("From the year’s bank transactions to filed and sealed accounts, in seven steps", "You do the accounts for one financial year at a time, once that year has ended. You begin with the file of the year’s transactions from your online bank, and you finish with accounts, minutes and filings that have been sent and then locked, so that nothing in them is changed by accident. Along the way you do the parts that only you can do, and the app does the rest and shows you what it did.", "how", "A squirrel pointing at a list of seven items on the wall, the first three ticked") + f"""
  {phase("Do the books", [
    ("1. Download the year’s transactions from your bank", "Download the year’s transactions from your online bank as a CSV file, which is a plain table of the year’s payments. The app reads files that use commas or semicolons, Norwegian dates and amounts, and either a single amount column or separate columns for money in and money out."),
    ("2. Answer the guide’s questions", "The guide is the part of the app that takes you through the year, line by line. It books bank fees, interest and dividends from the companies you own by itself, and asks you about the rest: what a transfer to you was, the balance on 31 December, any unpaid bills, and whether the board proposes a dividend."),
    ("The books have to agree with the bank", "If the balance in the books does not match the balance at the bank, the app goes no further with the year until the error is found. Your answers are saved as you go."),
  ])}
  {phase("Check them", [
    ("3. Attach the supporting documents", "Supporting documents are the papers that show an entry in the books is justified. The app tells you exactly which ones this year needs, and why, and it notices if one of them is changed after you have attached it."),
    ("4. Let an accountant look it over", "The app puts everything an accountant needs to check the year into a single file: your answers, the rules that were applied, the transactions, the tax calculation and the checks that were run. The file contains no national identity numbers."),
    ("5. Write and sign the minutes of the general meeting", "You give the app the date of the general meeting, and it writes the minutes from the accounts it has checked. You read them, correct whatever needs correcting, and sign."),
    ("Every figure is checked", "Before anything is written, the app runs the year’s transactions through its fixed bookkeeping rules and compares the result figure by figure. It also writes the specifications of the accounts and a SAF-T file, which is the standard format for handing over the books when the authorities ask for them."),
  ], " night")}
  {phase("Submit and lock the year", [
    ("6. Submit the three filings", f"The app writes the annual accounts (RR-0002), the tax return with its business specification (næringsspesifikasjon), and the shareholder register return (RF-1086). It sends them once you have seen what will be sent and confirmed it. The shareholder register return is then finished. The other two wait for you in Altinn, where you sign the annual accounts with BankID and press “Send inn” for the tax return. Sending from the app needs a one-off set-up with Maskinporten, the authorities’ log-in for programs, and {a(DOCS + 'maskinporten.en.md', 'the set-up guide')} takes you through it."),
    ("7. Lock the year and keep copies", "When the submission is confirmed, you lock the year. The app records a checksum of every file, so that any later change would show. It then puts encrypted copies of the year in at least three storage places that you choose, and checks them every year."),
    ("A log of everything that was done", "Everything the app has done, checked and written is recorded in a log that you can read. Lines are only ever added to it."),
  ])}
<section class="more"><h2>The four dates in the year</h2><div>{table(["When", "What is due", "To whom"], [
    ("31 January", "The shareholder register return (aksjonærregisteroppgaven, RF-1086)", "The Norwegian Tax Administration (Skatteetaten)"),
    ("31 May", "The tax return (skattemeldingen)", "The Norwegian Tax Administration (Skatteetaten)"),
    ("30 June", "The ordinary general meeting", "The company itself"),
    ("31 July", "The annual accounts (årsregnskapet)", "The Register of Company Accounts (Regnskapsregisteret)"),
])}<p class="fine table-note">When a Skatteetaten deadline falls on a Saturday, a Sunday or a public holiday, it moves to the next working day (skatteforvaltningsloven § 5-5, the Tax Administration Act), and the app shows the date it has moved to. The deadline at Regnskapsregisteret does not move, and the late fee starts on 1 August. “Add to calendar” in the app puts ten years of deadlines into your calendar, with a reminder before each one. Each deadline is explained in {ge("tre-innsendinger-og-frister", "the bookkeeping guide")}.</p></div></section>
<section class="more"><h2>How to get the app</h2><div><p>Download it for Mac, Windows or Linux from Releases on GitHub, and install it like any other program. {a(url("en", "download"), "Get started")} shows which file to choose and what to click the first time you open it.</p></div></section>""" + closing("en")


META[("en", "download")] = (f"Get started with {NAME}: download the app, set up your company and do the first year",
                            f"Download {NAME} for Mac, Windows or Linux, set up your company’s folder, choose where copies are kept and get ready to submit.",
                            f"Get started with {NAME}")


COMMANDS = [
    ("<code>ekorn</code>", "squirrel", "Shows where each year stands, what the next step is, and when the deadlines fall."),
    ("<code>ekorn start</code>", "start", "Creates <code>selskap.yaml</code>, the file that holds the company’s details, in a new folder."),
    ("<code>ekorn guide 2025</code> (<code>foer</code>)", "do the books", "Starts the guide, which books the year from the bank’s file of transactions and asks you one question at a time."),
    ("<code>ekorn receipts 2025</code> (<code>bilag</code>)", "supporting documents", "Shows which supporting documents the year needs, and attaches them."),
    ("<code>ekorn review 2025</code> (<code>gjennomgang</code>)", "review", "Writes one file with everything your accountant needs to check the year."),
    ("<code>ekorn accountant 2025</code> (<code>regnskapsforer</code>)", "accountant", "Makes a package for your accountant, and reads their reply."),
    ("<code>ekorn minutes 2025</code> (<code>protokoll</code>)", "minutes", "Writes the minutes of the general meeting."),
    ("<code>ekorn config 2025</code>, <code>ekorn innsending 2025</code>", "figures, submission", "The first makes the figures and the second makes the files for the authorities. Neither sends anything."),
    ("<code>ekorn send 2025 …</code>", "send", "Submits one filing, after it has shown you what will be sent."),
    ("<code>ekorn lock 2025</code> (<code>laas</code>)", "lock", "Seals the year against later changes, once everything has been submitted and confirmed."),
    ("<code>ekorn lager</code>", "storage", "Looks after your storage places and the encrypted copies of each locked year."),
    ("<code>ekorn deadlines</code> (<code>frister</code>)", "deadlines", "Lists the deadlines, and writes a calendar file if you want one."),
    ("<code>ekorn letter gebyr</code> (<code>brev</code>)", "letter", "Tells you what a letter about a late-filing fee or a coercive fine means, and what to do today."),
    ("<code>ekorn sprak en</code>", "language", "Switches the app to English."),
    ("<code>selskap.yaml</code>, <code>bankeksport.csv</code>", "company, bank export", "The first file holds the company’s details, and the second holds the year’s transactions from the bank."),
    ("<code>regnskap.md</code>, <code>protokoll.md</code>", "accounts, minutes", "These are the accounts and the minutes, which are always written in Norwegian."),
]


DOWNLOAD_HELP = [
    ("Which file do I need?", "On a Mac, <code>ekorn-…-mac.dmg</code>. On Windows, <code>ekorn-…-windows-setup.exe</code>. On Linux, <code>ekorn-…-linux-x86_64.tar.gz</code>. The other files are the terminal program on its own, and checksums."),
    ("My computer won’t open the app", "The app is not signed with Apple or Microsoft, so your computer warns you the first time. On a Mac, click “Open Anyway” under System Settings → Privacy &amp; Security. On Windows, choose “More info” and then “Run anyway”."),
    ("How do I install it on Linux?", "Unpack the file and run <code>./install.sh</code>. Ekorn then appears in your applications menu."),
    ("How do I know the file is genuine?", "Each file carries a signed attestation from GitHub. Check it with <code>gh attestation verify &lt;file&gt; --repo mmichelli/Ekorn --source-ref refs/tags/v&lt;version&gt;</code>. The command needs GitHub’s command-line program <code>gh</code>, signed in with a free GitHub account. The checksum shows only that the download is complete, not who made the file."),
]


MORE_HELP = [
    ("Can I try it without my own company?", f"Yes. Put {a(REPO + '/blob/main/selskap.example.en.yaml', 'the example company')}, renamed to <code>selskap.yaml</code>, and {a(REPO + '/blob/main/bankeksport.example.csv', 'the example bank file')} in an empty folder, and do a year with made-up figures."),
    ("I have more than one company", "Give each company a folder of its own. You switch with “Open another company …” at the foot of the sidebar."),
    ("I want to use the terminal", "Run <code>ekorn sprak en</code> for English and <code>ekorn start</code> in a new folder. Fill in <code>selskap.yaml</code>, then do the year with <code>ekorn guide 2025 --bank statement.csv</code>. <code>ekorn help</code> shows the rest. The file holds national identity numbers, so never share it."),
    ("I want to build it myself", f"The source code and the instructions are {a(REPO + '#readme', 'on GitHub')} (in Norwegian)."),
]


def download():
    return page_head("Get started", "Download the app, make a folder for the books and do the first year. The app speaks English, but some of its files have Norwegian names.", "download", "A squirrel at a laptop with an arrow pointing down on the screen and a box beside it") + f"""
<section class="download">
  <h2>Download</h2>
  <ul class="platforms">
    <li data-system="mac"><a class="button" href="{RELEASES}">Download for Mac</a><span class="fine">macOS 14 or later</span></li>
    <li data-system="windows"><a class="button" href="{RELEASES}">Download for Windows</a><span class="fine">Windows 10 or 11</span></li>
    <li data-system="linux"><a class="button" href="{RELEASES}">Download for Linux</a><span class="fine">Ubuntu 24.04 or later</span></li>
  </ul>
  {YOUR_SYSTEM}
  <p class="fine">The buttons open the latest release on GitHub, where the files are. Not sure your company suits {NAME}? {a(e("check"), "Check first")}.</p>
  {faq_block(DOWNLOAD_HELP)}
</section>
<section class="steps five">
  <h2>How to begin</h2>
  <ol>
    <li><h3>Fill in the company</h3><p>Choose English in Settings, make a folder for the books and open it in {NAME}. The app fetches what it can from the Brønnøysund registers, and you fill in the rest.</p></li>
    <li><h3>Get the bank file</h3><p>Download last year’s transactions from your online bank as a CSV file.</p></li>
    <li><h3>Do the year</h3><p>{NAME} reads the file and asks you about anything it cannot know. {a(url("en", "how"), "How a year goes")}.</p></li>
    <li><h3>Choose where copies are kept</h3><p>Add at least three places under Storage, and print the recovery sheet. {ge("sikkerhetskopi", "About the copies")}.</p></li>
    <li><h3>Get ready to submit</h3><p>You register the company with Maskinporten once. Start early, because others have to approve it. {a(DOCS + "maskinporten.en.md", "How to set it up")}.</p></li>
  </ol>
</section>
<section class="more">
  <h2>More help</h2>
  <div>{faq_block(MORE_HELP)}
  {limits_line("en")}</div>
</section>
<section class="more wide">
  <h2>Norwegian words you will see</h2>
  <div>{table(["Command or file", "In English", "What it does"], COMMANDS)}</div>
</section>""" + closing("en")


PAGES = {"home": home, "how": how, "download": download}
