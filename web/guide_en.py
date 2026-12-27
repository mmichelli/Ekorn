"""«How to keep the books of a holding company»: the guide in English, one chapter per page.

The same chapters as guide.py, translated, in the same order.  The first argument of chapter() is
the chapter's Norwegian slug: it is the key that makes a chapter and its translation twins (the
English address comes from build.GUIDE_EN).  Link to another chapter with c("<norwegian slug>", text).
The laws are Norwegian: their names and every quotation from them («…») stay in Norwegian, with the
English around them saying what they mean.
"""
import guide
from build import LOOKED_UP_EN, META, NAME, SLUG, a, closing, e, ge, limits_line, page_head, scene, shot, table, url
from guide import box, law

CH = []


def chapter(slug, short, title, desc, lede, body, does=(), ask=(), laws=(), pic=""):
    CH.append(dict(slug=slug, short=short, title=title, desc=desc, lede=lede, body=body, does=does, ask=ask, laws=laws, pic=pic))


def c(slug, text):
    return ge(slug, text)


MODEL_EN = [
    ("Money in from the owner", "A shareholder loan (lån fra aksjonær), which is a liability, when the text at the bank says loan or you confirm it: the company then owes you the money. Otherwise the app asks whether it was a loan or equity. A contribution of equity other than money paid in for new shares in a capital increase, a further contribution of capital (tilleggsinnbetaling) for example, it does not book, and the year stops there"),
    ("Money paid in for new shares in a capital increase", "Share capital and share premium (overkurs), that is, paid-in equity, once the shareholders have paid in money for new shares and the increase has been registered in the Register of Business Enterprises (Foretaksregisteret) in the year. It is neither income nor a loan"),
    ("A dividend that a shareholding has declared but not paid by 31 December (not in the bank)", "Financial income in the year the dividend was declared, with a receivable as the other side of the entry. When the money arrives the year after, it is not new income"),
    ("A dividend received from a shareholding (a block of shares the company owns)", "Finance income. With an ownership share of 20 % or more it is booked as a dividend from a subsidiary, and otherwise as a dividend from other shares"),
    ("Money out to the owner, up to the dividend payable that has not yet been paid", "Reduces the dividend payable (avsatt utbytte), which is a liability, and leaves equity untouched. If the company also has a shareholder loan, you are asked whether the payment was a dividend or a repayment of the loan"),
    ("Money out to the owner that you confirm is a repayment, up to what the company still owes you", "Reduces the shareholder loan, which is a liability, and leaves equity untouched"),
    ("Money out to the owner as repayment of paid-in share premium", "Reduces the share premium once the general meeting has decided the repayment. It is not a dividend, and it touches neither the result nor other equity"),
    ("Money out to the owner beyond this", "The app asks what it was: a repayment of a shareholder loan, a dividend decided during the year, a loan to a shareholder or a repayment of capital"),
    ("The dividend for the financial year, which the board proposes (not in the bank)", "Dividend payable, a current liability. It reduces equity in the year the dividend relates to"),
    ("Interest income from the bank", "Other finance income. It is fully taxable, and the participation exemption (fritaksmetoden) does not apply to it"),
    ("Interest the bank charges to the account (debit interest)", "Interest expense"),
    ("A loan from another company", "A liability. At the end of the year the app asks what has been agreed about repayment: a loan that runs for more than a year is shown under other long-term loans (andre langsiktige lån), and a loan the lender can call in at any time is shown as short-term debt. Repayments reduce the loan, and the interest is an interest expense, whether it is paid from the account or added to the loan. If the lender is your own subsidiary, the interest goes on a line of its own, interest expense to group companies (rentekostnad til foretak i samme konsern), and the debt counts as debt to a group company"),
    ("A dividend or a sale price that the lender owes the company and has deducted from the loan", "This is a set-off (motregning), and no money passes through the account. The dividend is income in the year it was decided, and a sale is booked with its gain or loss in the year the shares passed to the buyer. The loan and the amount owed to the company then fall by the same sum. The set-off agreement is the supporting document"),
    ("A loan the company gives to another company", "A receivable, not an expense. Repayments reduce the receivable, and the interest is financial income that is fully taxable. The app does not book a loan to you or to those close to you"),
    ("A bank loan repaid in instalments", "Debt to credit institutions (gjeld til kredittinstitusjoner). What the company pays on the loan is divided at the end of the year according to the bank’s annual statement: the instalments reduce the debt, and the interest and fees are interest expenses"),
    ("Interest to Skatteetaten", "An interest expense. Interest that Skatteetaten has added to the tax is not deductible, and the app adds it back in the tax return. Late-payment interest, which runs when the tax is paid after its due date, is deductible. The app asks you which it is, and you enter the amount as the tax settlement (skatteoppgjøret) shows it"),
    ("Interest to the owner", "The app asks you what it was"),
    ("All other payments", "Operating expense. If the payment goes to the public authorities, as a tax, a fee or a fine, it is marked, because it is not always deductible"),
    ("The account is overdrawn on 31 December", "The app stops the year. An overdraft facility and an overdrawn account are outside the model"),
    ("Purchase of a shareholding", "A financial fixed asset, booked at cost. With control (more than 50 % of the votes) it is shares in a subsidiary, with significant influence (normally 20 % of the votes or more) an investment in an associate, and otherwise other shares"),
    ("Listed shares and units in Norwegian equity funds held in an account with a broker", "Booked from the file of the year’s movements at the broker. The money there is a deposit, and the shares stand at the lower of cost and market value on 31 December"),
    ("Shares that have fallen in value, when the fall is not expected to pass (not in the bank)", "A write-down, a financial expense that does not change taxable income. If the reason has gone in a later year, the write-down is reversed, at most up to cost"),
    ("Sale of a shareholding", "The cost price comes out of the balance sheet. The difference between the cost price and the sale price is a gain or loss on the realisation of shares, and is booked as a finance item"),
    ("Sale of a shareholding where the buyer has not paid everything by 31 December", "The sale is booked in the year the shares passed to the buyer, and what the buyer owes stands as a receivable. When the money arrives, it is not a new gain"),
    ("Payment of tax to Skatteetaten", "Reduces tax payable (betalbar skatt), which is a liability. The payment is not an expense"),
    ("Advance tax (forskuddsskatt) that comes to more than the tax the company owes", "Advance tax is set from the previous year’s tax, so it can be more than this year’s. What the company has overpaid is owed to it by Skatteetaten, and is not an expense"),
    ("Tax the company gets back from Skatteetaten", "Settles what the company was owed. The interest Skatteetaten pays on the amount is income in the accounts but is not taxable, and the app leaves it out of taxable income in the tax return. You enter the interest as the tax settlement shows it. If the money has not come back by 31 December, the app stops the year"),
    ("Last year’s tax assessed at a different amount than the accounts set aside", "The tax in the annual accounts is an estimate, and the tax settlement (skatteoppgjøret) can show another amount. You enter the tax as the tax settlement shows it, and the difference is booked as tax expense this year, without changing this year’s taxable income. If the tax was assessed at nil, or the accounts had no tax at all, the app stops the year"),
    ("Last year’s tax that is not collected because the tax settlement (skatteoppgjøret) shows less than 100 kr (not in the bank)", "The tax payable is written off against this year’s tax expense, which is lower by the same amount. If the tax was 100 kr or more, or if Skatteetaten claimed a different amount, the app asks you"),
    ("A deferred tax asset (utsatt skattefordel) that was already in the balance sheet (not in the bank)", "At the end of the year you choose whether it should follow the loss carried forward, stay as it is or be taken out of the balance sheet. The change is a tax expense, and nothing is paid"),
    ("A bill for the year that was unpaid on 31 December (not in the bank)", "An operating expense in the year, with accounts payable (leverandørgjeld) as the other side of the entry. When the bill is paid the following year, that is not a new expense. If the bill came to more than you set aside, only the difference is an expense in the year it is paid"),
]

BILAG_EN = [
    ("An expense that is not a bank fee, or a bill that has not been paid", "The invoice or the receipt", "required"),
    ("A dividend decided and paid during the year", "The minutes of the general meeting that decided the dividend", "required"),
    ("A purchase or sale of shares", "The purchase agreement or the contract note", "required"),
    ("Payment of tax", "The tax settlement", "required"),
    ("Tax under 100 kr that is not collected", "The tax settlement", "required"),
    ("Tax the company gets back, tax assessed at a different amount, and interest to or from Skatteetaten", "The tax settlement", "required"),
    ("The money in the bank account on 31 December", "The bank’s annual statement (årsoppgaven)", "required"),
    ("Money you have lent the company", "The loan agreement", "required"),
    ("The opening balance and last year’s figures, when you have typed them in yourself", "Last year’s annual accounts, as they were filed", "required"),
    ("A loss carried forward that you have typed in yourself", "Last year’s tax return, as it was filed", "required"),
    ("A dividend the company has received", "The dividend statement from the company that paid it", "recommended"),
]

DATES_EN = [
    ("31 January", "The shareholder register return (aksjonærregisteroppgaven, RF-1086)", "The Tax Administration (Skatteetaten)", "The share capital, who owns the shares, changes during the year, and dividends paid out"),
    ("31 May", "The tax return (skattemeldingen), with the business specification (næringsspesifikasjonen)", "The Tax Administration (Skatteetaten)", "The finished accounts, and the tax value (formuesverdi) of the shares the company owns, which is their value for tax purposes"),
    ("30 June", "The ordinary general meeting (ordinær generalforsamling)", "The company itself", "The annual accounts, which are to be approved, and the board’s proposal for a dividend"),
    ("31 July", "The annual accounts (årsregnskapet)", "The Register of Company Accounts (Regnskapsregisteret) in Brønnøysund", "The adopted annual accounts with notes, and the date they were adopted"),
]

STEPS_EN = [
    ("1. The bank file", "Download the year’s transactions from your online bank as a CSV file", "Reads the file, including the Norwegian formats with semicolons and separate columns for money in and money out"),
    ("2. The guide in the app", "Answer the questions only you can answer", "Books the rest by the locked model, a fixed set of rules for each kind of bank line, explains every choice, and stops at whatever it cannot book"),
    ("3. Supporting documents", "Attach invoices, minutes and the bank’s annual statement", "Says which documents the year needs and why, and notices if a supporting document is changed"),
    ("4. Review", "Send one file to your accountant", "Gathers your answers, the rules, the transactions, the tax calculation and the checks into that file, without your national identity number"),
    ("5. Minutes", "Give the date the general meeting was held", "Writes the minutes from the checked accounts"),
    ("6. Files and submission", "Give the tax value of the shares, confirm the submission, and sign in Altinn with BankID", "Makes the annual accounts, the tax return and the shareholder register return, and sends them once you have confirmed"),
    ("7. Lock", "Confirm that everything has been submitted", "Locks the year with checksums, so that any later change shows, and puts encrypted copies in the storage places you have chosen"),
]


chapter("aret-steg-for-steg", "The whole year, in the right order",
        "Holding company accounts step by step: from the bank file in January to a year filed and archived",
        "How to keep the books of a passive holding company yourself: the work in the right order, from the bank’s annual statement in January to a year filed and archived.",
        "This is what has to be done through the year, and in what order. The work does not follow the deadlines, because the accounts have to come first: all three filings are drawn from them.",
        f"""<h2>Why a company that “does nothing” still has to keep accounts</h2>
<p>A holding company is a limited company (aksjeselskap, AS), and limited companies have a duty to prepare accounts. Anyone with that duty under regnskapsloven, the Accounting Act, also has a duty to keep books (bokføringsloven, the Bookkeeping Act, § 2), however little happens in the company. Twelve bank fees and one interest payment make thirteen entries, and every one of them has to be booked.</p>
<p>In return, a <em>passive</em> holding company, one that only owns shares and has a bank account, has very few kinds of event. Once you have learnt them, each year looks much like the last.</p>
<h2>The order, from January to the summer</h2>
<ol>
<li><strong>January: gather the material.</strong> Download all of last year’s transactions from your online bank as a file, and keep the annual statement (årsoppgaven) the bank sends you. It documents what was in the account on 31 December.</li>
<li><strong>Do the books for the year.</strong> Go through every line from the bank and decide what it was. Most lines decide themselves, such as a bank fee or interest. {c("bokforingsmodellen", "What is booked, line by line")}.</li>
<li><strong>Add what the bank does not show.</strong> That means bills for the year that were unpaid on 31 December, and the dividend the board proposes for the year.</li>
<li><strong>Reconcile with the bank.</strong> The balance the accounts arrive at must be the same as the one the bank gives for 31 December. If it is not, a line is missing or something has been booked wrongly, and that has to be found before you go on.</li>
<li><strong>Document it.</strong> Whatever requires one must have a supporting document (bilag), a document that shows the entry is justified, such as an invoice or an agreement. {c("bilag", "Supporting documents: the papers behind the figures")}.</li>
<li><strong>Work out the tax.</strong> In a quiet year it is usually zero. {c("skatt-og-underskudd", "Tax, and losses from earlier years")}.</li>
<li><strong>Have someone who knows the subject look it over</strong>, especially in the first year. {c("sporsmal-til-regnskapsforer", "What to ask your accountant")}.</li>
<li><strong>File the shareholder register return</strong> (aksjonærregisteroppgaven) by 31 January. If you have not managed to do the whole year by then, you at least need to know who owned the shares and what dividend has been paid out.</li>
<li><strong>File the tax return</strong> (skattemeldingen) by 31 May. It needs the tax value of the shares (formuesverdien), which is their value for tax purposes, and you find it in the shareholder statement (aksjeoppgaven, RF-1088) from Skatteetaten.</li>
<li><strong>Hold the general meeting</strong> (generalforsamlingen) by 30 June. There you approve the accounts and decide on any dividend, and you write minutes of it. {c("protokollen", "The general meeting and its minutes")}.</li>
<li><strong>Send the annual accounts</strong> (årsregnskapet) to the Register of Company Accounts (Regnskapsregisteret) no later than one month after they have been adopted, and before 1 August.</li>
<li><strong>Lock the year and keep it.</strong> The accounts and the supporting documents must be available to produce for five years. {c("lasing-og-oppbevaring", "Locking and keeping the year")}.</li>
</ol>
<h2>Who does what when you use {NAME}</h2>
{table(["Step", "You do", f"{NAME} does"], STEPS_EN)}
<h2>Three common mistakes</h2>
<ul>
<li><strong>Starting in July.</strong> By then the deadline for the general meeting has passed, nobody has remembered the tax value of the shares, and everything is urgent at once.</li>
<li><strong>Correcting the result instead of what it is built on.</strong> If a figure is wrong, then a bank line or a decision is wrong. Correct that, and work the year out again.</li>
<li><strong>Leaving a transfer to yourself unresolved.</strong> It has to be one particular thing, and it must be possible to document what it was. Read about {c("lan-fra-eier", "loans from the owner")} and about {c("utbytte-og-dekning", "dividends")}.</li>
</ul>""",
        ["Shows where each year stands and what the next step is, when you type <code>ekorn</code> in the terminal or look at the year’s card in the app.",
         "Stops the year if the balance does not agree with the one the bank gives.",
         "Saves your answers as you go, so you can take a break and carry on later."],
        ["Whether the company has a financial year that does not follow the calendar year."],
        [("bokfl", "2", "those with a duty to prepare accounts have a duty to keep books"), ("bokfl", "4", "the basic bookkeeping principles"),
         ("asl", "5-5", "the ordinary general meeting within six months"), ("rskl", "8-2", "the annual accounts are sent no later than one month after they are adopted")], pic="how")

chapter("tre-innsendinger-og-frister", "What to file, and when",
        "Holding company: what has to be filed, and when? Three filings and four deadlines",
        "The shareholder register return on 31 January, the tax return on 31 May, the general meeting on 30 June, the annual accounts on 31 July: what each is, and what lateness costs.",
        "The company has to send three things to the authorities and hold one general meeting, and the dates are the same every year. Here is what each of them is, who receives it, and what happens if you are late.",
        f"""{table(["When", "What", "To whom", "You need"], DATES_EN)}
<p class="fine">The deadlines of 31 January and 31 May are the ones {NAME} shows. If one of them falls on a weekend, the deadline may move, so check this year’s date with Skatteetaten. The deadlines of 30 June and 31 July follow from the provisions listed at the foot of the page.</p>
<h2>The shareholder register return, 31 January</h2>
<p>Limited companies must give information about matters that bear on how their shareholders are taxed: the share capital and the shares, who owned them, changes during the year, dividends paid out, and the shares’ tax value when they are not listed on a stock exchange (skatteforvaltningsloven, the Tax Administration Act, § 7-7). The return has to be filed even in a year when nothing has changed.</p>
<p>This is where your national identity number (fødselsnummer) is needed, and it is the only reason the number is in the accounts folder at all.</p>
<h2>The tax return, 31 May</h2>
<p>The company must file a tax return with information about its wealth, income and deductions (skatteforvaltningsloven § 8-2). For a limited company the business specification (næringsspesifikasjonen) is part of it: an attachment that sets out the accounts in the way Skatteetaten wants them. In a quiet year it shows a small loss, which the company carries forward to later years. {c("skatt-og-underskudd", "How the tax is worked out")}.</p>
<p>The tax return also needs the <strong>tax value of the shares</strong> the company owns, and that cannot be read from the bank. You will find it in the shareholder statement (aksjeoppgaven, RF-1088), which Skatteetaten sends to shareholders, and it often arrives only some way into the winter. If the value is not there, ask the company you own shares in.</p>
<h2>The general meeting, 30 June</h2>
<p>Within six months of the end of the financial year, the company must hold its ordinary general meeting, the meeting that approves the annual accounts and decides whether a dividend is to be paid (aksjeloven, the Limited Liability Companies Act, § 5-5). Regnskapsloven, the Accounting Act, says the same from the other side: the annual accounts must be adopted no later than six months after the end of the financial year (§ 3-1). {c("protokollen", "About the general meeting and its minutes")}.</p>
<h2>The annual accounts, 31 July</h2>
<p>No later than one month after the annual accounts have been adopted, they must be sent to the Register of Company Accounts (Regnskapsregisteret) in Brønnøysund, together with the date on which they were adopted (regnskapsloven § 8-2). {c("arsregnskapet", "What the annual accounts contain")}.</p>
<h2>If you are late</h2>
<ul>
<li><strong>The annual accounts:</strong> if they have not been sent before 1 August of the year after the financial year, the company must pay a late-filing fee (forsinkelsesgebyr) until they have been filed, though for no more than 26 weeks. If the fee is not paid within three weeks of a demand for payment, the board members are jointly and severally liable for it, which means that each of them can be made to pay the whole amount. Regnskapsregisteret can waive the fee when the delay is due to circumstances beyond the company’s control, or when special reasons of fairness justify it (regnskapsloven § 8-3).</li>
<li><strong>The tax return and the shareholder register return:</strong> when the information has not been given by the deadline, Skatteetaten can impose a coercive fine (tvangsmulkt) that runs for each day. In total it cannot exceed 50 times the court fee (rettsgebyret), and it can be reduced or dropped when there are special reasons (skatteforvaltningsloven § 14-1).</li>
<li><strong>The general meeting:</strong> the provisions at the foot of the page set no fee of their own for a late general meeting. But the annual accounts cannot be sent before they have been adopted, so if the meeting is late, the annual accounts are late too.</li>
</ul>
<p><strong>If you have had a letter about a late-filing fee or a coercive fine, file first.</strong> The late-filing fee runs until the annual accounts have been filed, and the coercive fine exists to get the information in. Apply for a waiver afterwards. {a(e("deadline"), "What to do once the letter has come")}.</p>
<p>How large the fee and the fine are, and how to apply for a waiver, you will find at {a("https://www.brreg.no/", "the Brønnøysund Register Centre (Brønnøysundregistrene) at brreg.no")} and {a("https://www.skatteetaten.no/", "Skatteetaten at skatteetaten.no")}. Read the amounts there: theirs are the figures that apply, and they can change from year to year.</p>
<h2>How you actually submit</h2>
<p>{NAME} sends the three filings from the app once you have seen what will be sent and confirmed it. You then sign the annual accounts in Altinn with BankID, and send the tax return there with “Send inn”. The first time, the company has to be set up with Maskinporten, the public service that gives a program permission to submit on the company’s behalf. {a(e("send"), "How to submit")}.</p>""",
        ["Shows the four dates with the number of days left, and tells you when a deadline has passed.",
         "Makes the annual accounts (RR-0002), the tax return (RF-1028) with the business specification (RF-1167), and the shareholder register return (RF-1086) as files, and checks them against the authorities’ own schemas.",
         "Sets the date the annual accounts were adopted to the meeting date in the minutes.",
         "Sends the filings when you ask it to and have confirmed (<code>ekorn send</code>, or “Submit” in the window), and tells you if a reply did not come through."],
        ["This year’s exact deadline when a date falls on a weekend.", "Applying for a waiver of a fee or a coercive fine."],
        [("sktfvl", "7-7", "information about shareholders"), ("sktfvl", "8-2", "the duty to file a tax return"), ("sktfvl", "14-1", "coercive fines"),
         ("asl", "5-5", "the ordinary general meeting"), ("rskl", "3-1", "the annual accounts are adopted within six months"), ("rskl", "8-2", "filing with Regnskapsregisteret"), ("rskl", "8-3", "the late-filing fee")],
        pic="filings")

chapter("bokforingsmodellen", "What is booked, line by line",
        "Bookkeeping for a holding company: what is booked, line by line",
        "Every kind of line on a passive holding company’s bank statement, and where it goes in the accounts: bank fees, interest, dividends, loans from the owner, and tax.",
        "This is where each line from the bank ends up in the accounts. A passive holding company has only sixteen kinds of event, and each of them is always booked the same way. We call that fixed set of rules the locked model, and it is why a bank file can become a set of accounts almost mechanically.",
        f"""<h2>All sixteen events, and where they are booked</h2>
{table(["Event at the bank", "Booked as"], MODEL_EN)}
<p>There are no other accounts, and no income other than dividends from the shares the company owns, interest from the bank, and gains when a shareholding is sold. The result is therefore usually a small loss, equal to the operating expenses less the bank interest, unless the company has received a dividend.</p>
<h2>Three things that surprise most people</h2>
<h3>When you take out a dividend, equity does not necessarily change</h3>
<p>If the dividend was provided for in last year’s accounts, it stands as a debt from the company to you, and the payment merely settles that debt. Equity was reduced in the year the dividend related to, not in the year the money went.</p>
<h3>Tax you pay is not an expense</h3>
<p>The tax expense is booked in the year the tax relates to, with tax payable as a liability in the balance sheet. When you pay it the following year, the liability disappears. If you also book the payment as an expense, you have booked the tax twice.</p>
<p>If the tax is small, it may never be collected: «Skatte- og avgiftskrav samt tilgodebeløp ... som alene utgjør under 100 kroner, betales eller tilbakebetales ikke» (skattebetalingsforskriften, the Tax Payment Regulations, § 10-4-1). In other words, a tax claim or refund that on its own comes to less than 100 kroner is neither paid nor repaid. The liability is then written off the following year, and that year’s tax expense is lower by the same amount (§ 10-4-3). If the tax was not paid from the account, {NAME} asks what the tax settlement showed.</p>
<h3>A bill belongs to the year it relates to</h3>
<p>If the invoice from Brønnøysund came in December and was paid in January, it is an expense in the old year and a liability on 31 December. The payment in January is not a new expense.</p>
<h2>What the model does not guess at</h2>
<p>The value of a locked model lies in what it refuses to do. Anything that does not fit unambiguously in a single row is marked, and you are asked about it:</p>
<ul>
<li>transactions that fit none of the rows</li>
<li>unusually large amounts</li>
<li>money out to you without a dividend payable to cover it</li>
<li>money out to you that could be either a dividend or a repayment of a loan</li>
<li>a dividend not covered by distributable equity, that is, by what the company may lawfully pay out</li>
<li>money in from you that looks like a capital increase</li>
<li>a fee to the public authorities, which is not a bank fee even if the text at the bank says «gebyr» (fee)</li>
</ul>
<h2>The principles in the law that the model rests on</h2>
<p>Bokføringsloven, the Bookkeeping Act, § 4 lists ten basic principles. Four of them explain most of the model: <strong>completeness</strong> (all transactions are to be booked), <strong>reality</strong> (what is booked must result from events that actually took place), <strong>documentation</strong> (what is booked must be documented in a way that shows it is justified) and <strong>traceability</strong> (there must be an audit trail in both directions between the documentation, the specifications and the reporting).</p>
<p>The books must be up to date within the deadlines for mandatory financial reporting, and no less often than every four months (§ 7). Those required to keep books who have fewer than 600 supporting documents a year may bring them up to date no later than the deadlines for mandatory financial reporting (bokføringsforskriften, the Bookkeeping Regulations, § 4-1). An amendment to § 7 has been passed, with effect from 2030.</p>
<h2>The overviews you must be able to produce</h2>
<p>The company must be able to produce, among others, a bookkeeping specification, an account specification, a supplier specification and a specification of withdrawals by the owners (bokføringsloven § 5): overviews of the entries in order, by account, by supplier, and of what the owners have taken out. For a holding company they are short, but it must be possible to produce them.</p>""",
        ["Runs every line of the bank file through the model, and shows which rule decided where it was booked.",
         "Asks you about the rest, one question at a time, and explains what each answer does to the accounts.",
         "Checks every figure in the accounts against the model before anything is written, and makes the specifications.",
         "Stops at whatever falls outside. You do not need to know the account numbers, because the app sets them itself."],
        ["Anything that was marked and that you are unsure of.", "Whether a payment to the public authorities is deductible."],
        [("bokfl", "4", "the basic bookkeeping principles"), ("bokfl", "5", "specifications of mandatory financial reporting"), ("bokfl", "7", "bookkeeping and keeping the books up to date"),
         ("bokff", "4-1", "keeping the books up to date with few transactions"), ("rskl", "6-1", "the layout of the income statement")], pic="home")

chapter("datterselskap-eller-andre-aksjer", "The shares the company owns",
        "Subsidiary or other shares? The thresholds of 20, 50 and 90 per cent",
        "How the shares a holding company owns are booked: at cost, as a subsidiary above 50 per cent, with a dividend line of their own from 20 per cent, and 90 per cent for tax.",
        "This is how the shares the company owns appear in the accounts. They are booked at what the company paid for them, and three percentage thresholds decide where in the balance sheet they stand, which line the dividend appears on, and whether the dividend is taxed.",
        f"""<h2>The shares stand at what they cost</h2>
<p>A shareholding is booked as a financial fixed asset, at what the company paid for it. It is not written up because the company you own shares in is doing well. This is one of the places where the accounts and the question of what the company is really worth go their separate ways.</p>
{table(["Threshold", "What it decides", "Where the rule is"], [
    ("More than 50 % of the votes", "Whether the shareholding stands in the balance sheet as shares in a subsidiary (datterselskap)", "Regnskapsloven (the Accounting Act) § 1-3, aksjeloven (the Limited Liability Companies Act) § 1-3"),
    ("20 % or more", f"Whether the shareholding stands in the balance sheet as an investment in an associate (tilknyttet selskap), and which line the dividend appears on in the income statement: dividends from subsidiaries and associates, or from other investments. This is how {NAME} books it", "Regnskapsloven § 1-4, and the layouts in §§ 6-1 and 6-2"),
    ("More than 90 % of the shares and the votes", "Whether the dividend the company receives is wholly tax-free, or whether three per cent of it is taxable", "Skatteloven (the Tax Act) § 2-38, sixth ledd, see § 10-4"),
])}
<h2>When the company has control: a subsidiary</h2>
<p>A company is a parent company when it has a controlling influence over another company. It always has that when it owns enough shares to represent a majority of the votes, or when it has the right to appoint or remove a majority of the board (aksjeloven § 1-3). Control can also follow from an agreement.</p>
<p>The distinction matters for more than the line the shareholding stands on: a company with shares in a subsidiary must be stated to be a parent company in its annual accounts. A parent company in a small group may nevertheless choose not to prepare group accounts (regnskapsloven § 3-2, third ledd).</p>
<p>A company with a subsidiary also counts as a company in a group under the rule that limits the deduction for interest (skatteloven § 6-41), even when the group is small and prepares no group accounts. The tax return must then list the net interest expense of each company in the Norwegian part of the group. {NAME} asks which company provides the list, and draws it up when it is yours. If the interest comes to more than 25 million kroner in all, the deduction may be cut, and the app stops the year.</p>
<h2>When the company has significant influence: an associate</h2>
<p>Even without control, the company may have significant influence over another company. The other company is then an associate, and the shareholding has a line of its own in the balance sheet, «Investeringer i tilknyttet selskap» (investments in associates). Significant influence «skal normalt anses å foreligge når den regnskapspliktige eier så mange aksjer eller andeler at de representerer minst 20 prosent av stemmene i foretaket» (regnskapsloven § 1-4): it is normally taken to exist when the company owns enough shares to represent at least 20 per cent of the votes. Otherwise the shareholding stands as other shares (andre aksjer).</p>
<p>The annual accounts as {NAME} sends them have no line of their own for an associate, so there the shareholding stands under other shares. In the business specification (næringsspesifikasjonen) that goes with the tax return it has a code of its own, 1332.</p>
<h2>The 90 per cent threshold applies only to tax</h2>
<p>The threshold is <em>more than</em> nine tenths, and the requirement must be met at the end of the income year (skatteloven § 10-4). If the company owns exactly 90 %, that is not enough. {c("fritaksmetoden", "About the participation exemption and the three per cent")}.</p>
<h2>When the company buys or sells shares</h2>
<p>When the company buys, the cost price goes into the balance sheet. When it sells, the cost price comes out, and the difference from the sale price is a gain or a loss. Under the participation exemption (fritaksmetoden) the gain is tax-free and the loss is not deductible, so both appear in the income statement but are kept out of the tax calculation.</p>""",
        ["Reads the ownership share from <code>selskap.yaml</code>, the file with the company’s details: more than 50 % is booked as a subsidiary, 20 % or more as an associate, and the rest as other shares. At exactly 50 %, or when the ownership share is missing, it asks.",
         "Moves an associate out of other shares in a previous year that was booked before the line existed, in the comparative figures as well.",
         "Lets you override it when the votes do not follow the ownership share, or when control follows from an agreement.",
         "Asks at the end of the year whether the company owns, or has owned during the year, shares in a foreign company, and stops the year when the answer is yes.",
         "Asks for the agreement or the contract note as a supporting document when shares are bought or sold."],
        ["Control or significant influence that follows from an agreement, or from voting rights that do not follow the ownership share.", "Whether a shareholding has fallen permanently in value, and what it is then worth. The app books the write-down once you give the value, but the judgment is yours.", "Foreign shareholdings."],
        [("asl", "1-3", "groups and controlling influence"), ("rskl", "1-3", "groups under the Accounting Act"), ("rskl", "1-4", "associates"), ("rskl", "3-2", "small groups may choose not to prepare group accounts"), ("sktl", "6-41", "the interest deduction in groups"),
         ("rskl", "6-1", "the lines of the income statement"), ("sktl", "10-4", "more than nine tenths"), ("sktl", "2-38", "the participation exemption")])

chapter("bilag", "Supporting documents: the papers behind the figures",
        "Supporting documents for a holding company: what must be documented, and for how long?",
        "The supporting documents a passive holding company needs, such as invoices, the minutes behind a dividend and the bank’s annual statement, and how long to keep them unchanged.",
        "Everything booked in the accounts must be backed by a supporting document (bilag), a document that shows the entry is justified. Here are the documents a holding company needs, and how long they must be kept. The list is short, and the bank has already made most of it.",
        f"""<h2>What the law requires</h2>
<p>What has been booked must be documented. The documentation must have correct and complete content, show that the entry is justified, and <strong>not be changed after it has been issued</strong> (bokføringsloven, the Bookkeeping Act, § 10). At the year end there must also be documentation for every item in the balance sheet that is not insignificant (§ 11). That is why the bank’s annual statement is a supporting document: it documents the money in the account.</p>
<h2>The supporting documents an ordinary year needs</h2>
{table(["What was booked", "The supporting document", "Requirement"], BILAG_EN)}
<p>Bank fees and bank interest are documented by the bank’s own statements, so for those you need nothing more.</p>
<h2>What people forget</h2>
<ul>
<li><strong>The bank’s annual statement.</strong> It comes in January, so download it straight away.</li>
<li><strong>The invoice from Brønnøysund</strong> and other public fees. An invoice like that is not a bank fee, and needs a supporting document of its own.</li>
<li><strong>The loan agreement</strong> when you have put money into the company. Write it the same day.</li>
<li><strong>The minutes</strong> behind a dividend. They must be dated before the money was transferred.</li>
<li><strong>The shareholder statement (aksjeoppgaven, RF-1088)</strong> from Skatteetaten. It gives the tax value of the shares (formuesverdien).</li>
</ul>
<h2>How long to keep it</h2>
<p>The annual accounts, the specifications, and the documentation of what has been booked and of the balance sheet must be kept for five years after the end of the financial year. Agreements that concern the business, and correspondence containing material additional information, must be kept for three years and six months (bokføringsloven § 13). The material must be kept in order, protected against destruction, loss and alteration, and be possible to read and print throughout the period.</p>
<p>The minutes of the general meeting are an exception the other way: they must be kept for as long as the company exists (aksjeloven, the Limited Liability Companies Act, § 5-16).</p>
<h2>What changes from 2027</h2>
<p>An amendment to bokføringsloven § 10 has been passed with effect from 1 January 2027, requiring electronic invoices between those who have a duty to keep books, with a transition period. A holding company sends no invoices, but it does receive some. Whether your company must be able to receive electronic invoices is a question to take to an accountant.</p>""",
        ["Works out which supporting documents the year needs from what has actually been booked, and says which are required and which are recommended.",
         "Copies the file into the year’s folder and records it with a checksum, a fingerprint calculated from its contents. If the file is changed or goes missing, the check tells you.",
         "Will not attach a file that contains your national identity number.",
         "Warns you about required supporting documents that are missing, before the year is locked."],
        ["Whether the company must be able to receive electronic invoices from 2027.", "What counts as good enough documentation when the original has gone."],
        [("bokfl", "10", "documentation of booked information"), ("bokfl", "11", "documentation of the balance sheet"), ("bokfl", "13", "keeping the material"), ("asl", "5-16", "the minutes are kept for the life of the company")],
        pic="receipts")

chapter("lan-fra-eier", "When you lend the company money",
        "Shareholder loans to your own AS: how they are booked, and how they are repaid",
        "When you put money into your holding company: the shareholder loan, the loan agreement, repayment, and why a loan from the company to you is something else entirely.",
        "If you have put money into the company, the company owes it to you. It is the simplest item in the whole of the accounts as long as you keep it apart from the dividend, and this is how.",
        f"""<h2>When you put money in</h2>
<p>A payment in from you is booked as a <strong>shareholder loan</strong> (lån fra aksjonær), a liability. It is neither income for the company nor equity. Write a short loan agreement giving the amount, the date, whether the loan bears interest, and when it is to be repaid.</p>
<p>The alternative is a capital increase, in which it is the share capital that rises, not the debt. That requires a resolution of the general meeting and registration in the Register of Business Enterprises (Foretaksregisteret). {NAME} books the money paid in once the shareholders have paid for new shares and the increase has been registered in the year.</p>
<h2>When the company pays you back</h2>
<p>A repayment reduces the debt. It affects neither the result nor equity, and it is not income for you. You cannot repay more than the company owes you.</p>
<p>It becomes difficult when the company has <em>also</em> provided for a dividend to you, because then a payment can be two things. A dividend is taxable for you and goes into the shareholder register return (aksjonærregisteroppgaven). A repayment of a loan is neither. Only you know what the payment was, and you should decide that before you transfer the money, not afterwards.</p>
<h2>When the company lends to you</h2>
<p>A loan from the company to you is not the mirror image of your loan to the company. The company may give credit to a shareholder only within what it could pay out as a dividend, and adequate security must be provided (aksjeloven, the Limited Liability Companies Act, § 8-7). For a personal shareholder, credit from the company is treated as a dividend for tax purposes (skatteloven, the Tax Act, § 10-11, fourth ledd). And any transfer of value that benefits the shareholder counts as a distribution (aksjeloven § 3-6).</p>
<p>There is therefore no neutral way to “borrow a little” from the company, and {NAME} stops when it happens.</p>
<h2>Agreements between you and the company</h2>
<p>The board must approve agreements between the company and a shareholder in which what the company provides has a fair value of more than 2.5 % of the balance sheet total in the most recently approved annual accounts, and it must prepare a statement on the agreement. Among the exceptions are agreements in which what the company provides is worth less than 100 000 kr, and agreements made in the ordinary course of business on ordinary terms (aksjeloven § 3-8). Whether your loan agreement is covered is a question for an accountant.</p>
<h2>Interest on the loan</h2>
<p>The loan can be interest-free or bear interest. Interest to the owner is outside the model, so {NAME} stops at it and asks you.</p>""",
        ["Books money in from you as a shareholder loan when the text at the bank says loan or you confirm it, and otherwise asks whether it was a loan or equity.",
         "Asks what a payment was when the company both has a dividend payable and owes you money.",
         "Blocks a repayment that is larger than the loan.",
         "Requires the loan agreement as a supporting document.",
         "Stops the guide in the app at a loan from the company to you."],
        ["Whether the agreement must be dealt with by the board under aksjeloven § 3-8.", "Interest on the loan, and your tax on the interest.", "Anything that looks like a loan from the company to you or to those close to you."],
        [("asl", "8-7", "credit to shareholders"), ("asl", "3-6", "what counts as a distribution"), ("asl", "3-8", "agreements with shareholders"), ("sktl", "10-11", "credit to a personal shareholder is treated as a dividend, fourth ledd")])

chapter("utbytte-og-dekning", "How much dividend the company can pay",
        "Dividends from a holding company: how much can it pay out? Aksjeloven § 8-1",
        "How much a holding company can pay out, who decides it, a dividend provided for against one decided during the year, and why a resolution is never backdated.",
        "This is how much the company can pay out to you, and how the dividend is decided. A dividend is the one item that does not start at the bank: first comes a decision, then a payment, and the law sets limits on both.",
        f"""<h2>How much the company can pay out</h2>
<p>The company may pay a dividend only so far as it still has, after the distribution, net assets that cover the share capital and the rest of its restricted equity. The calculation must be based on <strong>the balance sheet in the most recently approved annual accounts</strong> (aksjeloven, the Limited Liability Companies Act, § 8-1, first ledd).</p>
<p>For a small holding company this means in practice that what stands as share premium and other equity can be paid out, as long as the total does not become negative.</p>
<p>On top of that comes a requirement that cannot be calculated: the company must have <strong>adequate equity and liquidity</strong> (forsvarlig egenkapital og likviditet) after the distribution (§ 8-1, fourth ledd, see § 3-4). It is the board that has to judge that.</p>
<h2>Who decides</h2>
<p>The general meeting decides on a dividend on the board’s proposal, and it cannot decide on a higher dividend than the board has proposed or accepts (§ 8-2). If you are the sole shareholder and the sole board member, there are still two roles and two steps: first the proposal, then the decision.</p>
<h2>Two ways to pay out</h2>
<h3>A dividend for the financial year</h3>
<p>The board proposes the dividend when the accounts are drawn up. It then stands as a <strong>dividend payable</strong> (avsatt utbytte), a current liability on 31 December, and reduces equity in the year the dividend relates to. The general meeting decides on it when it approves the annual accounts, and the payment afterwards merely settles the debt.</p>
<p>This is what makes the minutes a genuine supporting document: they decide something that has not yet been paid out.</p>
<h3>A dividend decided during the year</h3>
<p>The company can also decide on a dividend later in the year, on the basis of the most recently approved annual accounts. The dividend must then be covered in <em>that</em> balance sheet, and this year’s result cannot be used to cover it. The resolution must be dated no later than the day the money goes.</p>
<p>The law also has rules on authorising the board to decide (§ 8-2, second ledd) and on interim balance sheets. {NAME} does not book those.</p>
<h2>When the money must be paid</h2>
<p>The payment date cannot be set later than six months after the dividend was decided (§ 8-3).</p>
<h2>A resolution is never backdated</h2>
<p>If the money has already gone without a resolution, you cannot repair that with minutes that pretend there was one. The payment is then something else: a repayment of a loan you have made to the company, a loan to you, or an unlawful distribution. If anything has been distributed contrary to the law, the recipient must as a rule return what was received (aksjeloven § 3-7).</p>
<h2>The tax on your side</h2>
<p>A dividend to a personal shareholder is taxable income for you after the deduction for the shielding allowance (skjerming), and it is grossed up before it is taxed (skatteloven, the Tax Act, § 10-11). The company reports the distribution in the shareholder register return. Your own tax is outside this guide.</p>""",
        ["Works out whether a proposed dividend is covered, and blocks the choice, giving the reason, when it is not.",
         "Treats a provision as a distribution under § 8-1, in the same way as a payment.",
         "Requires cover in the most recently approved balance sheet, and not in this year’s, for a dividend decided during the year.",
         "Never makes a resolution after the event. If the dividend has already been paid, the minutes describe it as something that has happened.",
         "Keeps the meeting date, because the shareholder register return the following year needs the date the dividend was decided."],
        ["Whether equity and liquidity are adequate after the distribution.", "Dividends on an interim balance sheet or under an authority given to the board.", "What to do when money has been taken out without a resolution.", "Your personal tax."],
        [("asl", "8-1", "what may be distributed"), ("asl", "8-2", "the decision on a dividend"), ("asl", "8-3", "payment within six months"), ("asl", "3-4", "adequate equity and liquidity"),
         ("asl", "3-7", "unlawful distributions"), ("sktl", "10-11", "tax on dividends")], pic="dividend")

chapter("fritaksmetoden", "The participation exemption and the three per cent",
        "The participation exemption and the 3 % rule for holding companies, explained with an example",
        "Why dividends and share gains are tax-free for a holding company, when three per cent of a dividend is taxed all the same, and the exception for ownership above 90 per cent.",
        "The participation exemption (fritaksmetoden) is the rule under which a company largely pays no tax on gains and dividends on shares, and it is the reason holding companies exist. Here is how it works, and why three per cent of the dividend is taxable all the same.",
        f"""<h2>The main rule: no tax on income from shares</h2>
<p>Limited companies are exempt from tax on gains from the realisation of shares and on dividends that have been lawfully paid out, and they have no right to deduct losses (skatteloven, the Tax Act, § 2-38, first and second ledd). The money can therefore stay in the holding company and be invested further without being taxed on the way.</p>
<h2>The exception: three per cent of the dividend</h2>
<p>Three per cent of a dividend that is exempt under the participation exemption must nonetheless be treated as taxable income (§ 2-38, sixth ledd, letter a). The rule applies to <strong>dividends</strong>. Letter a does not mention gains.</p>
<h2>No three per cent when the company owns more than 90 %</h2>
<p>The three per cent rule does not apply to a dividend that a company receives from another company in the same group, when the conditions in § 10-4, first ledd, are met (§ 2-38, sixth ledd, letter c). § 10-4 requires the parent company to own more than nine tenths of the shares and to hold a corresponding share of the votes, and requires both to be the case at the end of the income year.</p>
{table(["Ownership share", "A dividend of 100 000 kr gives taxable income of"], [("More than 90 %", "0 kr"), ("90 % or less", "3 000 kr")])}
<h2>A worked example</h2>
<p>Suppose the company owns 40 % of a Norwegian limited company and receives 100 000 kr in dividend. It has 1 500 kr in expenses and 300 kr in interest from the bank.</p>
{table(["", "Amount"], [("3 % of the dividend", "3 000 kr"), ("Interest income", "300 kr"), ("Operating expenses", "− 1 500 kr"), ("Taxable income", "1 800 kr"), (f"Tax, at the 22 % {NAME} works with", "396 kr")])}
<p>In the accounts the year shows a profit of 98 404 kr, that is, the dividend and the interest less the expenses and the tax. The difference between the accounting result and the taxable income is exactly the 97 % of the dividend that is exempt.</p>
<h2>What the participation exemption does not cover</h2>
<ul>
<li>Income from holdings in companies in low-tax countries outside the EEA, and from certain holdings in low-tax countries within the EEA.</li>
<li>Dividends and gains on holdings outside the EEA, when the company has not owned at least ten per cent of the capital and the votes for two years.</li>
<li>Dividends, to the extent that the company paying them gets a deduction for the distribution.</li>
</ul>
<p>All of this is in § 2-38, third ledd, and it is why foreign shareholdings belong with an accountant.</p>
<h2>Interest, expenses and your own tax</h2>
<p>Interest from the bank is ordinary income and fully taxable, and the expenses are deductible. The participation exemption applies to the company and not to you: if you take the money on out to yourself, it is taxed in your hands.</p>""",
        ["Applies the three per cent rule from the ownership share you have given: more than 90 % gives no taxable part, and 90 % or less gives three per cent.",
         "Keeps gains and losses on the sale of a shareholding out of the tax calculation.",
         "Books a tax expense and tax payable when the taxable income turns positive.",
         "Shows the tax calculation step by step in the review file, the file you send to your accountant."],
        ["Foreign shareholdings, and the exceptions in the third ledd.", "When the share of the votes differs from the ownership share.", "The tax rate for the year. It is set in the Storting’s tax resolution (skattevedtaket), and you should have it confirmed for the year you are doing."],
        [("sktl", "2-38", "the participation exemption, with the three per cent rule in the sixth ledd"), ("sktl", "10-4", "more than nine tenths of the shares and the votes")], pic="dividend")

chapter("skatt-og-underskudd", "Tax, and losses from earlier years",
        "Tax return for a holding company with no business activity: tax and losses carried forward",
        "How the tax is worked out for a passive holding company: interest and three per cent of dividends, less expenses and losses from earlier years. And why a quiet year gives zero.",
        "This is how the tax is worked out. In a quiet year the interest is smaller than the fees, so the taxable income is negative and the tax is zero, and the company carries the loss forward to later years.",
        f"""<h2>How the tax is worked out</h2>
<ol>
<li>Three per cent of the dividend the company has received, if the ownership share is 90 % or less</li>
<li>plus the interest income</li>
<li>less the operating expenses and the interest expenses</li>
<li>less losses carried forward from earlier years</li>
<li>multiplied by the tax rate, if the total is positive</li>
</ol>
<p>{NAME} works with 22 % and rounds the tax down to whole kroner: «Ved beregning av skatte- og avgiftskrav avrundes beløpet ned til nærmeste hele krone» (skattebetalingsforskriften, the Tax Payment Regulations, § 10-4-4), which is to say that a tax claim is rounded down to the nearest whole krone. The rate is set by the Storting for each year, so have it confirmed for the year you are doing.</p>
<h2>A quiet year in figures</h2>
{table(["", "Amount"], [("Interest income", "38 kr"), ("Bank fees", "− 125 kr"), ("Taxable income", "− 87 kr"), ("Tax", "0 kr"), ("Loss to carry forward", "87 kr")])}
<h2>Losses you carry with you</h2>
<p>A deduction is given for losses the taxpayer has had in an earlier year, and older losses must be deducted in full before newer ones (skatteloven, the Tax Act, § 14-6). The losses therefore pile up, and they are used on the day the company has taxable income, for example three per cent of a dividend.</p>
<p>That is why you need to know how large the losses carried forward (fremførbart underskudd), the sum of the losses from earlier years, were when the first year you do yourself began. The figure is in last year’s tax return.</p>
<h2>When there actually is tax</h2>
<p>If the taxable income is positive, the tax expense must stand on a line of its own in the income statement, after the result before tax and before the result for the year (regnskapsloven, the Accounting Act, § 6-1). In the balance sheet it stands as <strong>tax payable</strong> (betalbar skatt) on 31 December. When the tax is paid the following year, the payment settles the liability and is not a new expense.</p>
<h2>Why the accounts and the tax return show different figures</h2>
<p>A dividend the company receives is income in full in the accounts, but only three per cent of it (or nothing) in the tax return. A gain on the sale of shares appears in the result, but not in the tax base. The tax return explains the difference.</p>
<h2>Expenses that are not deductible</h2>
<p>Late-filing fees, coercive fines, additional tax, fines and gifts are expenses in the accounts, but as a rule they are not deductible for tax. If you tell the wizard that a payment is one of these, it stays in the profit and loss account and the tax return adds it back, so that it does not lower the tax. {NAME} does not decide this for you: a payment to a public body that is recorded as an ordinary expense is marked, and whether it is deductible is a question for your accountant.</p>
<h2>The value of the shares</h2>
<p>The tax return must also include the tax value (formuesverdi) of the shares the company owns, which is their value for tax purposes. It is in the shareholder statement (aksjeoppgaven, RF-1088) from Skatteetaten, and cannot be worked out from the bank.</p>""",
        ["Asks about losses carried forward in the first year, and carries them on from year to year.",
         "Works out the tax by the calculation above, and shows each step in the review file.",
         "Shows the calculated tax beside the tax expense booked, when the files for the tax return are made.",
         "Writes the tax return in whole kroner, and rejects a balance sheet that does not balance.",
         "Marks payments to the public authorities that have been booked as expenses."],
        ["The tax rate for the year.", "Whether fees and fines paid to the public authorities are deductible.", "Losses carried forward, when you take over from someone else.", "The tax value, if it is not in the shareholder statement (RF-1088)."],
        [("sktl", "14-6", "carrying losses forward"), ("sktl", "2-38", "three per cent of dividends"), ("rskl", "6-1", "the tax expense as a line of its own"), ("sktfvl", "8-2", "the tax return")])

chapter("arsregnskapet", "The annual accounts",
        "Annual accounts for a holding company: what they contain, and who signs them",
        "The annual accounts of a small holding company: income statement, balance sheet and notes, the rules for small companies, who signs, and filing with Brønnøysund.",
        "The annual accounts (årsregnskapet) are the document anyone can look up in Brønnøysund, and the one the board signs. Here is what they consist of, and which parts of them a holding company actually fills in.",
        f"""<h2>What the annual accounts consist of</h2>
<p>The annual accounts must contain an income statement, a balance sheet and notes. A cash flow statement is required only of medium-sized and large companies (regnskapsloven, the Accounting Act, § 3-2).</p>
<h2>Why your company counts as a small company</h2>
<p>A holding company with a few shareholdings is almost always a small company (lite foretak) under the thresholds in regnskapsloven § 1-5, and often a micro company (mikroforetak). Micro companies are those that do not exceed more than one of these limits: a balance sheet total of 5 million kroner, sales revenue of 10 million kroner, and 10 full-time equivalents. For small companies the thresholds are 84 million, 168 million and 50 full-time equivalents. Small companies may follow the Act’s exemption rules (§ 3-1), and micro companies follow the rules for small companies unless otherwise provided.</p>
<h2>The income statement</h2>
<p>The layout, the list of lines the income statement must have, is in § 6-1. A passive holding company uses only a few of them:</p>
{table(["Line", "What goes there"], [
    ("Other operating expenses (annen driftskostnad)", "Bank fees, fees to Brønnøysund, and the accountant’s fee"),
    ("Income from investments in subsidiaries and associates (inntekt på investering i datterselskap og tilknyttet selskap)", "Dividends from shareholdings of 20 % or more"),
    ("Income from other investments (inntekt på andre investeringer)", "Dividends from smaller shareholdings"),
    ("Other finance income (annen finansinntekt)", "Interest from the bank"),
    ("Other finance expenses (annen finanskostnad)", "Interest the bank charges to the account"),
    ("Gain or loss on the sale of shares (gevinst eller tap ved salg av aksjer)", "A finance item, when a shareholding has been sold"),
    ("Tax expense (skattekostnad)", "When the taxable income is positive"),
    ("Result for the year (årsresultat)", "What is added to or taken from equity"),
])}
<p class="fine">If the company has sold a shareholding during the year, look in the review file to see which line the gain or loss ends up on in the file for Brønnøysund, and ask an accountant to confirm that it is right.</p>
<h2>The balance sheet</h2>
<p>On one side stands what the company owns: shares in subsidiaries, investments in associates, other shares, and the money in the bank. On the other side stand share capital, share premium and other equity, and liabilities such as the shareholder loan, dividend payable, tax payable and accounts payable. The two sides must be equal. If they are not, something is wrong, and the error must be found before anything is sent.</p>
<h2>The notes</h2>
<p>The notes are the additional information in the annual accounts, and they are part of them. If you submit with {NAME}, whatever the form has fields for is filled in, such as the number of full-time equivalents (zero). If the company owns «andre aksjer» (other shares), the annual accounts must have a note on the shares as an attachment. {NAME} makes it with the book value and a statement that the shares are valued at cost, and sends it with the annual accounts. Which other notes a small company must have is something you should go through with an accountant in the first year.</p>
<h2>Who signs, and when the accounts are final</h2>
<p>The annual accounts must be signed by every member of the board, and by the general manager (daglig leder) if the company has one (§ 3-5). They are adopted, that is, finally approved, by the general meeting within six months of the end of the year, and sent to the Register of Company Accounts (Regnskapsregisteret) no later than one month after they have been adopted (§§ 3-1 and 8-2).</p>""",
        ["Makes the annual accounts for Brønnøysund (RR-0002) as a file, from the checked accounts.",
         "Takes the date the annual accounts were adopted from the meeting date in the minutes, and tells you when the minutes are missing.",
         "Does not make the files when the accounts no longer agree with what they are built on, that is, the bank file and your answers.",
         "Sends the annual accounts when you ask it to (<code>ekorn send &lt;year&gt; aarsregnskap</code>). They have been filed once you have signed in Altinn with BankID.",
         "Makes the note on shares when the company owns «andre aksjer» (other shares), and sends it as an attachment."],
        ["The notes, and what a holding company must disclose.", "Whether the company needs a directors’ report (årsberetning)."],
        [("rskl", "1-5", "micro companies and small companies"), ("rskl", "3-1", "the duty to prepare annual accounts"), ("rskl", "3-2", "the contents of the annual accounts"), ("rskl", "3-5", "signing"),
         ("rskl", "6-1", "the layout"), ("rskl", "8-2", "filing")])

chapter("protokollen", "The general meeting and its minutes",
        "Minutes of the general meeting of a holding company with one shareholder",
        "What the minutes of an ordinary general meeting must contain, the simplified procedure when you are the sole shareholder, who signs, and three mistakes that are easy to make.",
        "Even a company with one owner must hold a general meeting every year, and its minutes (protokollen) are the proof of what was decided. They must be kept for as long as the company exists, so it pays to write them correctly the first time.",
        f"""<h2>What the general meeting must do</h2>
<p>Within six months of the end of the financial year, the company must hold its ordinary general meeting. The meeting must consider and decide on the approval of the annual accounts, including the payment of a dividend, and any other business that belongs to it (aksjeloven, the Limited Liability Companies Act, § 5-5).</p>
<h2>Without a meeting: the simplified procedure</h2>
<p>If no shareholder objects, a matter can be dealt with without a physical meeting, electronically included (§ 5-7). All the shareholders must be given the opportunity to take part, and the board members must be given the opportunity to comment. For a sole shareholder who is also the board, this is the practical way to do it.</p>
<p>The minutes must then state that the matter was dealt with under § 5-7, and when, record the decision, <strong>be dated and signed by the chair of the board</strong> or by the person the general meeting appoints, and be sent to all the shareholders (§ 5-7 a). If the company has more than one shareholder, they must also state the numbers of votes cast.</p>
<h2>With a meeting</h2>
<p>If the general meeting is held as a meeting, the minutes must state its time and form, record the decisions with the outcome of the votes, and be signed by the person chairing the meeting and by at least one other person chosen from among those taking part (§ 5-16).</p>
<h2>How long they must be kept</h2>
<p>The minutes must be kept for as long as the company exists, and be available to the shareholders (§§ 5-7 a and 5-16). That is longer than anything else in the accounting material.</p>
<h2>What minutes usually contain</h2>
<ul>
<li>who took part, and that the matter was dealt with by the simplified procedure</li>
<li>that the annual accounts for the year were approved</li>
<li>how the result for the year is allocated</li>
<li>whether a dividend is to be paid, how much, and when it is paid</li>
<li>the date and a signature</li>
</ul>
<h2>Three mistakes that are easy to make</h2>
<ul>
<li><strong>The wrong date.</strong> Write the date the meeting was actually held. It is used as the date the annual accounts were adopted and, the following year, as the date the dividend was decided.</li>
<li><strong>More dividend than the balance sheet allows.</strong> See {c("utbytte-og-dekning", "how much dividend the company can pay")}.</li>
<li><strong>Minutes written after the money went.</strong> A resolution cannot be backdated.</li>
</ul>""",
        ["Asks the date the general meeting was held, and writes the minutes from the checked accounts.",
         "Never dates anything in the future, and makes no files for the authorities if the meeting date is before the end of the year.",
         "Does not write over minutes you have corrected. They are yours.",
         "Notices when the minutes were made before the accounts or the meeting date changed, and stops the year from being locked.",
         "You must read the minutes yourself, correct anything that does not match what happened, and sign them."],
        ["Business other than the accounts and the dividend, such as electing the board, changing the articles of association, or opting out of an audit.", "A company with several shareholders who do not agree."],
        [("asl", "5-5", "the ordinary general meeting"), ("asl", "5-7", "the simplified general meeting"), ("asl", "5-7a", "minutes under the simplified procedure"), ("asl", "5-16", "minutes")])

chapter("saf-t", "SAF-T and the rule changes from 2027",
        "SAF-T for a holding company: what it is, and what changes from 2027",
        "SAF-T is the standard format in which the accounts are handed over. What applies to small limited companies today, what changes from 2027 and 2030, and what is still unclear.",
        "SAF-T is a standard file with the whole of the accounts, the one you must be able to hand over when someone asks for it. Nobody asks until there is an inspection, and then they ask quickly, so here is what applies to a small company today, and what changes from 2027.",
        f"""<h2>What SAF-T is</h2>
<p>SAF-T Financial is Skatteetaten’s standard format for exchanging accounting data: an XML file with the chart of accounts, the balances and every single entry. It is what accounting systems export, and what other systems can read in.</p>
<h2>What applies today</h2>
<p>Booked information that is available electronically in the first place must remain so for three years and six months after the end of the financial year (bokføringsloven, the Bookkeeping Act, § 13 b). Those who must keep the information electronically available must be able to reproduce it in a standardised form, which is to say as SAF-T (bokføringsforskriften, the Bookkeeping Regulations, § 7-8).</p>
<p>As the regulations read on {LOOKED_UP_EN}, those required to keep books whose turnover is under 5 million kroner are exempt from the requirement of electronic availability (§ 7-7, third ledd, of the regulations). Those who keep the information electronically all the same are covered by the format requirement (§ 7-8).</p>
<h2>What has been amended</h2>
{table(["From", "What changes", "What it means for a holding company"], [
    ("1 January 2027", "The exemption for a turnover under 5 million kroner falls away. A new exemption for very low turnover does not apply to those with a duty to prepare accounts, and so not to an AS", "The company must be able to deliver SAF-T when asked to"),
    ("1 January 2027", "Electronic invoices between those who have a duty to keep books, with a transition period to the end of 2029", "The company sends no invoices, but it does receive some. Whether it needs to be able to receive electronic invoices is unclear"),
    ("1 January 2030", "The books must be kept in an electronic accounting system", f"Whether {NAME} meets the law’s definition is unclear"),
])}
<p class="fine">The table is an interpretation of the amendments as they have been published in Norsk Lovtidend, not of text that has come into force, and the interpretation has not been made by an accountant. Have it confirmed before you rely on it.</p>
<h2>A backup is also a requirement</h2>
<p>There must be a backup of electronic accounting material. It must be kept separately from the original and tested at least once a year (bokføringsforskriften § 7-2). {c("sikkerhetskopi", "About the backup")}.</p>
<h2>Why the file is useful in any case</h2>
<p>The SAF-T file is your accounts in a format that belongs to no supplier. If you change tools, or an accountant takes over, the file can be read into the new system.</p>""",
        ["Writes the general ledger, all the entries, as SAF-T Financial every time the year is checked: version 1.30 up to and including the 2026 financial year, and 1.40 from 2027.",
         "Includes the accounts, the owners, the suppliers when accounts payable have been booked, and each supporting document with a reference to its documentation.",
         "Never writes a national identity number in the file.",
         "The app does not itself check the file against Skatteetaten’s schema. A script for the developers and the project’s automated tests do that."],
        ["What the changes from 2027 mean for your company.", "Whether the company needs to be able to receive electronic invoices.", f"Whether {NAME} is an «elektronisk regnskapssystem» (an electronic accounting system) in the law’s sense from 2030."],
        [("bokfl", "13b", "electronic availability"), ("bokff", "7-7", "electronic availability, and the exemption"), ("bokff", "7-8", "reproduction in a standardised form"), ("bokff", "7-2", "backups")])

chapter("lasing-og-oppbevaring", "Locking and keeping the year",
        "Keeping the accounts for five years: how to lock a finished year",
        "The accounts must be kept for five years, protected against change. What you must keep, where it may be kept, and how a lock with checksums makes any change visible.",
        "A year that has been filed must not be changed, and it must be possible to produce it as it was for five years. Here is what the law requires of keeping the material, and what it means that {N} locks a finished year.",
        f"""<h2>What the law requires</h2>
<p>Two of the basic bookkeeping principles are about this: <strong>storage</strong>, in a form that keeps the material readable, and <strong>security</strong> against unauthorised alteration, deletion or loss (bokføringsloven, the Bookkeeping Act, § 4).</p>
<p>The annual accounts, the specifications and the documentation must be kept in Norway for five years after the end of the financial year. The material must be kept in order, securely protected against destruction, loss and alteration, and be available to the inspecting authorities throughout the period in a form that makes later checking possible (§ 13).</p>
<h2>Where the accounts may be kept</h2>
<p>The main rule is that they are kept in Norway. Electronic accounting material may be kept in another EEA country, in the United Kingdom or in Switzerland, but the tax office must then be told in writing what is kept where, and it must be possible to print the material in Norway (bokføringsforskriften, the Bookkeeping Regulations, § 7-5). If you keep the accounts in a cloud service, it is therefore worth knowing where that service stores its data. {NAME} asks which country each storage place, each place you have chosen to keep copies, is in, writes the letter to the tax office when it is another EEA country, the United Kingdom or Switzerland, and refuses every other country.</p>
<h2>What must be kept</h2>
<ul>
<li>the accounts and the specifications</li>
<li>the bank file and the bank’s annual statement</li>
<li>every single supporting document</li>
<li>the minutes, which must be kept for as long as the company exists</li>
<li>what was filed, and the receipts for it</li>
</ul>
<h2>What it means that the year is locked</h2>
<p>A lock is a list of the checksum of every file in the year, a fingerprint calculated from its contents, together with the closing balance and the checksum of the previous year’s lock. If a file is changed by so much as one character, its checksum no longer matches. And because each lock refers to the one before, the years hang together in a chain, so that you cannot replace one year without the next giving it away.</p>
<p>The lock prevents nothing. It only makes changes <em>visible</em>.</p>
<h2>When you find an error in a locked year</h2>
<p>Do not change the locked year. Correct the error with a supporting document in the year that is open, with an explanation that refers to the original. If the error affects a tax return or annual accounts that have already been filed, it may be necessary to file again, and you should settle that with an accountant.</p>
<h2>Git, if you use it</h2>
<p>You do not need git, the tool developers use to keep a history of files. But if you put the folder in a <strong>private</strong> git repository, you get a history of what the accounts said and when. The supporting documents, the bank file and the files with national identity numbers are kept out of git, so git becomes your working notebook and not the archive.</p>""",
        ["<code>ekorn laas</code> locks the year with a SHA-256 checksum of every file, the closing balance and the previous year’s lock. It asks first, because a lock cannot be undone.",
         "Does not lock until the files for the authorities exist, and warns you about required supporting documents that are missing.",
         "<code>ekorn kontroller</code> works everything out again and tells you if a file has been changed, deleted or added, or if the next year does not open with what the previous one closed with.",
         "Never writes new files in a locked year.",
         f"Puts encrypted copies of the locked year in your storage places, and checks them every year. {c('sikkerhetskopi', 'About the backup')}.",
         "Keeps a log of everything that has been done, with the checksum of every file that was written."],
        ["An error in a year that has been filed.", "Whether the way you keep the accounts meets the requirements, especially in a foreign cloud service."],
        [("bokfl", "4", "storage and security, nos. 8 and 9"), ("bokfl", "13", "keeping the material for five years"), ("bokff", "7-5", "keeping the material in other EEA countries"), ("asl", "5-16", "the minutes")], pic="lock")

chapter("sikkerhetskopi", "Backups",
        "Backing up the accounts: encrypted, kept apart and tested",
        "The accounts must have a backup, kept apart from the original and tested every year. How {N} puts encrypted copies in at least three places you choose, and checks them yearly.",
        "A computer can be stolen, and a disk can stop working. The accounts must survive both for five years, and here is what the law requires of the backup, and how {N} makes and checks it.",
        f"""<h2>What the law requires</h2>
<p>There must be a backup of electronic accounting material. It must be kept <strong>separately from the original</strong>, and the copy must be tested <strong>at least once a year</strong>. There must also be a record of what has been copied, how often, and where the original and the copy are kept (bokføringsforskriften, the Bookkeeping Regulations, § 7-2). The rules on where the material may be kept and how it must be protected apply to the copy just as they do to the original.</p>
<h2>Three things to decide</h2>
<h3>What goes in?</h3>
<p>Everything from the year: the accounts, the bank file, the supporting documents, the minutes, the SAF-T file and what was filed. If you use git, remember that the supporting documents and the bank file are not in it.</p>
<h3>Where should it be kept?</h3>
<p>Somewhere other than on your computer, and preferably in several places. {NAME} calls them storage places and asks for at least three: with only two, one can vanish and the other fail before you notice anything. A storage place can be:</p>
<ul>
<li><strong>a folder</strong>, for example on a USB disk or a NAS, or a folder that Jottacloud or Syncthing mirrors</li>
<li><strong>S3 storage</strong> with a provider in Norway</li>
<li><strong>a friend’s storage place</strong>, which you get access to with an invitation code</li>
</ul>
<p>If the copy is encrypted, you do not need to trust the place with the contents. The place must still be somewhere the storage rules allow, and {NAME} refuses places outside the EEA, the United Kingdom and Switzerland.</p>
<h3>Can it be read?</h3>
<p>A copy that has never been tried is only a hope. Open it at least once a year, which is exactly what the annual check does.</p>
<h2>The key to the copies</h2>
<p>An encrypted copy is worthless without its key. If you lose both the computer and the key, nobody can read the copies, and that in itself is a problem for the duty to keep the material. Print the recovery sheet, keep it somewhere safe, and never keep it with the copies.</p>
<h2>When your accountant needs to read the copies</h2>
<p>If your accountant is to be able to read the copies, you add the accountant’s public key. New copies can then be read by both of you, but only you can change the list of them without it being noticed.</p>""",
        ["<code>ekorn ny-nokkel</code> makes the encryption key. You do this only once.",
         "<code>ekorn lager</code>, or “Storage” in the window, takes you through three steps: you choose where the copies are to be kept, try the place, and make the first copy.",
         "Makes the copies when the year is locked. The whole year goes in, the supporting documents and the bank file as well, encrypted with the encryption tool age, and each copy is read back and checked.",
         "The annual check (<code>ekorn lager kontroller</code>, “Check now”) fetches each copy, unlocks it and checks it, and copies again wherever a copy is missing or has been changed. It reminds you when a year has passed.",
         "Writes the record <code>fortegnelse.md</code>: what has been copied, how often, where the original and the copies are kept, and when they were last tested.",
         "Makes the recovery sheet (<code>ekorn lager gjenopprettingsark</code>), and gives your accountant read access (<code>ekorn lager regnskapsforer</code>).",
         "Never deletes a copy until five years have passed since the end of the financial year."],
        ["Whether a particular cloud service is a lawful place to keep the accounts.", "Whether the letter to the tax office has been filled in correctly, when a storage place is outside Norway."],
        [("bokff", "7-2", "backups"), ("bokfl", "13", "keeping the material"), ("bokff", "7-5", "keeping the material outside Norway")], pic="private")

chapter("sporsmal-til-regnskapsforer", "What to ask your accountant",
        "What should I ask my accountant? A checklist for a holding company",
        "The questions that get the most from the hour when an accountant looks over your holding company: the opening balance, losses, payments to the owner, deductions and changes in the law.",
        "A good review with an accountant is an hour with the right questions. Here they are, arranged by subject, and they are exactly the questions the app cannot answer for you.",
        f"""<h2>Before the meeting</h2>
<p>Send the review file, the one file {NAME} makes with everything your accountant needs to see, together with last year’s adopted annual accounts and last year’s tax return. Say that the accounts have been kept by a fixed model, and include the link to {a(e("accountant"), "the page for accountants")}.</p>
<h2>The first year</h2>
<ul>
<li>Does the opening balance, the figures I started the year with, agree with last year’s adopted accounts?</li>
<li>How large are the losses carried forward at the start of the year?</li>
<li>Is the cost price of each shareholding right, including where the shares were contributed when the company was founded?</li>
<li>Has the company opted out of an audit, and has that been registered?</li>
<li>Is the company a passive holding company, or is there something in it that falls outside?</li>
</ul>
<h2>Money between you and the company</h2>
<ul>
<li>Have the payments to me been classified correctly?</li>
<li>Must the loan agreement be dealt with by the board under aksjeloven (the Limited Liability Companies Act) § 3-8?</li>
<li>Are equity and liquidity adequate after the dividend I want to take?</li>
<li>If I have taken money out without a resolution, what do we do now?</li>
</ul>
<h2>Tax</h2>
<ul>
<li>Is the tax calculation right, and is the rate right for the year?</li>
<li>Are the expenses that have been marked deductible?</li>
<li>Has the three per cent rule been applied correctly to my ownership shares?</li>
<li>Is there anything about the shareholdings, for example that they are foreign, or recently bought or sold, that falls outside the participation exemption?</li>
<li>Is the tax value of the shares right?</li>
</ul>
<h2>The annual accounts</h2>
<ul>
<li>Which notes must the company have, and what should they say?</li>
<li>Are subsidiaries, associates and other shares in the right place?</li>
</ul>
<h2>What is coming</h2>
<ul>
<li>What do the changes to the bookkeeping rules from 2027 mean for the company?</li>
<li>Must the company be able to receive electronic invoices?</li>
<li>Is the way I keep the accounts good enough?</li>
<li>What must we do before the 2030 financial year, when the books must be kept in an electronic accounting system?</li>
</ul>
<h2>And finally</h2>
<p>Ask: «Er det noe her du ville ført annerledes?», which is to say, “Is there anything here you would have booked differently?” The answer is worth hearing, even when it is no.</p>""",
        [f"Makes the file with <code>ekorn gjennomgang &lt;year&gt; --til &lt;file&gt;</code>. {a(e('review'), 'About the review file')}.",
         "Marks what the app itself thinks an accountant should look at.",
         "Lets you correct what the accounts are built on, and run the guide in the app again, when your accountant finds something."],
        [], [], pic="accountant")

GLOSS_EN = [
    ("Aksjonærregisteroppgaven (the shareholder register return)", "The yearly return to Skatteetaten on who owns the shares in the company, what changes there have been, and what dividend has been paid out. The form is RF-1086."),
    ("Avsatt utbytte (dividend payable)", "A dividend the board has proposed for the financial year. It stands as a current liability on 31 December until it has been decided and paid."),
    ("Betalbar skatt (tax payable)", "The tax for the year, which stands as a liability in the balance sheet on 31 December and is paid the following year."),
    ("Bilag (supporting document)", "The document that shows an entry is justified, for example an invoice, an agreement, minutes, or a statement from the bank."),
    ("Bundet egenkapital (restricted equity)", "The share capital, and the other equity that cannot be paid out as a dividend."),
    ("Datterselskap (subsidiary)", "A company over which the holding company has a controlling influence, usually because it has the majority of the votes."),
    ("Eierpost (shareholding)", "A block of shares the holding company owns in another company."),
    ("Formuesverdi (tax value)", "The value for tax purposes of the shares the company owns. It is in the shareholder statement (aksjeoppgaven, RF-1088) from Skatteetaten."),
    ("Fremførbart underskudd (losses carried forward)", "Tax losses from earlier years, which are deducted on the day the company has taxable income."),
    ("Fri egenkapital (distributable equity)", "What can be paid out. In a small company it is in practice share premium and other equity, as long as the total does not become negative."),
    ("Fritaksmetoden (the participation exemption)", "The rule under which a company is exempt from tax on share gains and dividends (skatteloven § 2-38)."),
    ("Leverandørgjeld (accounts payable)", "A bill for the year that was unpaid on 31 December."),
    ("Lån fra aksjonær (shareholder loan)", "Money the owner has put into the company, and which the company is to pay back."),
    ("Næringsspesifikasjonen (the business specification)", "The attachment to the tax return in which the accounts are set out as Skatteetaten wants them. The form is RF-1167."),
    ("Passivt holdingselskap (passive holding company)", "A company that owns shares in other companies and otherwise has only bank charges and bank interest."),
    ("Protokoll (minutes)", "The written record of what the general meeting has decided."),
    ("RF-1028", "The tax return for companies."),
    ("RF-1088", "The shareholder statement (aksjeoppgaven), which Skatteetaten sends to every shareholder. As an owner of the shares, you take the tax value from it."),
    ("RR-0002", "The form on which the annual accounts are sent to Regnskapsregisteret."),
    ("SAF-T", "The standard format for handing over the accounts electronically, as a single file."),
    ("Sjablonregelen, tre prosent (the three per cent rule)", "The rule that three per cent of an exempt dividend is taxable all the same, except in a group where the ownership share is above 90 %."),
    ("Spesifikasjoner (specifications)", "The overviews the accounts must be able to give: all the entries in order, by account and by supplier, and the owners’ withdrawals."),
    ("Åpningsbalanse (opening balance)", "What stood in the balance sheet on 31 December of the year before the first year you do yourself, that is, the figures you start with."),
]

chapter("ordliste", "Glossary",
        "Holding company glossary: avsatt utbytte, fritaksmetoden, RF-1086 and the rest",
        "The Norwegian words you meet when keeping the books of a holding company, explained in plain English: avsatt utbytte, betalbar skatt, fritaksmetoden, RF-1086 and SAF-T.",
        "Here are the words you will meet, explained in plain English. You do not need to know them to use the app, but they are in the papers you sign.",
        '<dl class="facts">' + "".join(f"<div><dt>{k}</dt><dd>{v}</dd></div>" for k, v in GLOSS_EN) + "</dl>")


def index():
    toc = "".join(f'<li><a href="{url("en", "guide:" + ch["slug"])}"><b>{ch["short"]}</b><span>{ch["lede"]}</span></a></li>' for ch in CH)
    return page_head("How to keep the books of a holding company", f"What you need to keep the books of a passive holding company yourself, in {len(CH)} chapters that follow the year. Each chapter says what you have to do, which rule lies behind it, and what {NAME} does for you.",
                     "guide", "The squirrel reading an open book, with a pile of books, a small owl and three binders on the shelf") + f"""
<section class="more wide"><h2>The chapters</h2><ol class="toc">{toc}</ol></section>
<section class="more"><h2>How the guide was made</h2><dl class="facts">
<div><dt>Every provision has been looked up</dt><dd>Every reference to the law has been looked up in the current text from Lovdata’s open data on {LOOKED_UP_EN}, and is given with a link at the foot of its chapter.</dd></div>
<div><dt>Where the law gives no answer, the guide says so</dt><dd>Where the text of the law does not settle the matter, or the source has not been read, the guide says “check with an accountant”. Rates and fee amounts are not given, so you read those with the authorities themselves.</dd></div>
<div><dt>It is for passive holding companies</dt><dd>The guide is written for companies that own shares and have a bank account. Operating companies are subject to many rules that are not mentioned here.</dd></div>
<div><dt>It is not advice</dt><dd>The guide explains how the project has understood the rules, and you yourself are responsible for your accounts.</dd></div>
</dl></section>
<section class="more"><h2>Before you use it</h2><div>{limits_line("en")}</div></section>""" + closing("en")


META[("en", "guide")] = ("How to keep the books of a holding company yourself: a guide in 16 chapters",
                         "A guide to keeping a passive Norwegian holding company’s books yourself, from the bank file in January to the annual accounts in July, with the law cited in every chapter.",
                         "How to keep the books of a holding company")


def build():
    return guide.build(CH, "en", index)
