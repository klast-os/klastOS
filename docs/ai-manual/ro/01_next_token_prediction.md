# AI Demistificat: Construirea unui Nano-Transformer de la Zero pe klastOS și Orange Pi RV2

**Partea I: Demistificarea Inteligenței Artificiale și a Arhitecturii Transformer**

---

### Bun venit în atelierul AI cu capota ridicată

Inteligența Artificială modernă este prezentată adesea ca un număr de iluzionism. Tastezi o întrebare într-o fereastră de browser, aștepți jumătate de secundă și privești cum paragrafe fluente de cod, explicații tehnice sau povești curg pe ecran dintr-un centru de date îndepărtat, plin cu mii de **procesoare grafice** (**GPU** — *Graphics Processing Units*, cipuri construite pentru a executa mii de înmulțiri simple simultan). Pentru majoritatea programatorilor, inginerilor IT și autodidacților curioși, modelele lingvistice mari (*Large Language Models* — **LLM**) par ascunse în spatele a două ziduri intimidante: **sute de gigaocteți de ponderi opace** (*numite și **parametri** — reglajele numerice învățate și salvate în fișierul modelului*) și **articole științifice ticsite cu simboluri grecești și calcul diferențial**.

Adevărul eliberator din inima acestei cărți este mult mai simplu: **un model Transformer modern nu conține pic de magie, nu necesită calcul diferențial avansat pentru a fi înțeles sau rulat și se bazează exclusiv pe bucle aritmetice elementare pe care știi deja să le citești.** Pe parcursul Părții I (Capitolele 1–8), vom deschide această „cutie neagră” piesă cu piesă — folosind analogii din viața de zi cu zi, calcule verificabile pe hârtie și diagrame vectoriale la 300 DPI — și vom demonstra cum exact aceeași arhitectură care animă giganții de 70 de miliarde de parametri poate fi **cuantizată** (*comprimată prin rotunjirea numerelor zecimale voluminoase pe 32 de biți pe o grilă compactă de numere întregi pe 8 biți*) la **300 KB** și accelerată direct pe hardware (**`bare-metal`** — *fără niciun sistem de operare intermediar precum Linux sau Windows*) în **klastOS** și pe unitățile vectoriale RISC-V (*instrucțiuni CPU deschise care înmulțesc 32 de numere simultan*) ale plăcii **Orange Pi RV2**.

# Capitolul 1: Nicio magie, doar predicția următorului token

## 1.1 Dincolo de iluzie: ce face, de fapt, un model LLM?

Când porți un dialog cu un asistent AI modern și îl vezi cum îți explică o eroare de compilare în Rust sau cum îți schițează un circuit pe breadboard, tentația firească este să-ți imaginezi o minte digitală în miniatură ascunsă în server — cineva care îți cântărește întrebarea, își planifică un argument în trei paragrafe, consultă o enciclopedie internă și decide ce crede.

În realitate, nu se întâmplă nimic din toate acestea.

Dacă îngheți orice model LLM la jumătatea unei propoziții și inspectezi fiecare instrucțiune executată de procesor, nu vei găsi nici bază de date enciclopedică, nici motor logic de raționament și nicio amintire a conversațiilor de ieri. Sub capotă, un LLM este **o funcție matematică fără stare (*stateless*)** (*nu păstrează nicio memorie ascunsă între apeluri, exact ca o funcție pură `f(x)`*) care îndeplinește **o singură sarcină extrem de precisă**, repetată iar și iar:

> Primind la intrare șirul de fragmente de text (**tokeni** — *bucăți mici și reutilizabile de text, precum un cuvânt uzual, o silabă sau un semn de punctuație*) văzute până în acel moment, calculează un clasament de probabilități pentru **singurul fragment care are cele mai mari șanse să urmeze imediat după ele**.

Aceasta este întreaga fișă a postului. Un LLM nu scrie niciodată o pagină întreagă dintr-o singură mișcare, nu își planifică finalul frazei înainte de a alege primul cuvânt și nu își modifică „creierul” în timp ce îți răspunde. El prezice **o singură bucățică de text**, o lipește la coada textului existent și rulează exact același calcul de la capăt.

> [!TIP]
> **💡 Analogie — Bara de autocompletare de deasupra tastaturii telefonului**
> Deschide o aplicație de mesagerie pe telefon și tastează: `„Ajung în cinci”`. Privește cele trei sugestii apărute imediat deasupra tastaturii: **`minute`**, **`secunde`**, **`zile`**. Telefonul tău nu „înțelege” nici traficul din oraș, nici noțiunea umană de punctualitate — pur și simplu a observat, din milioane de mesaje obișnuite, că după `„Ajung în cinci”` urmează covârșitor de des cuvântul `„minute”`.
>
> Un Transformer modern este exact acea bară de autocompletare dusă la scară înaltă: în loc să privească doar ultimele două-trei cuvinte, el poate cântări simultan nuanțele din mii de cuvinte anterioare înainte să propună următoarea piesă.

## 1.2 Bucla autoregresivă: cum crește o frază cărămidă cu cărămidă

În informatică și statistică, un sistem care își ia propriul rezultat proaspăt generat și îl reintroduce la intrare pentru a prezice pasul următor se numește **autoregresiv** (*auto* = pe sine, *regresiv* = pornind de la valorile trecute). Orice interfață de chat în care vezi cuvintele apărând pe ecran silabă cu silabă, ca la un teleimprimator rapid, îți arată literalmente bătăile unei bucle `while` autoregresive în timp real.

Să urmărim patru pași concreți ai acestei benzi rulante pe **klastOS**, pornind de la **promptul** (*textul inițial pe care îl oferi modelului spre continuare*) `„Mochi a aprins”`, încărcat în **fereastra de context (*context window*)** (*memoria tampon glisantă a tokenilor recenți pe care modelul îi poate cuprinde simultan*):

![Bucla Autoregresivă — Câte un Singur Token Prezis la Fiecare Pas](../../assets/ai-manual/vec_ai_ch1_token_loop_ro.svg)
*Figura 1.1 — Bucla autoregresivă de generare. La fiecare pas, Nano-Transformer-ul cu ponderi înghețate citește fereastra curentă de tokeni, calculează distribuția de probabilități peste vocabular, alege un token câștigător (`„LED”`), îl adaugă la coada ferestrei de intrare și repetă procesul.*

Observă cum patru iterații transformă trei cuvinte într-o propoziție completă fără niciun strop de magie ascunsă:

1. **Pasul 1:**
   - **Fereastra de intrare:** `[„Mochi”, „a”, „aprins”]`
   - **Trecerea înainte (*forward pass*):** Numerele asociate celor trei tokeni trec prin straturile aritmetice fixe ale modelului.
   - **Clasamentul de ieșire:** `„LED”` (`74%`), `„verde”` (`15%`), `„ecran”` (`8%`), restul vocabularului (`3%`).
   - **Alegere și lipire:** Eșantionatorul selectează **`„LED”`**. Textul acumulat în memoria tampon (*buffer*) devine `„Mochi a aprins LED”`.
2. **Pasul 2:**
   - **Fereastra de intrare:** `[„Mochi”, „a”, „aprins”, „LED”]`
   - **Trecerea înainte:** *Exact aceeași* rețea înghețată rulează din nou pe lista de patru tokeni.
   - **Clasamentul de ieșire:** `„-ul”` (`68%`), `„roșu”` (`19%`), `„.”` (`9%`), altele (`4%`).
   - **Alegere și lipire:** Se alege **`„-ul”`**. Textul acumulat devine `„Mochi a aprins LED-ul”`.
3. **Pasul 3:**
   - **Fereastra de intrare:** `[„Mochi”, „a”, „aprins”, „LED”, „-ul”]`
   - **Clasamentul de ieșire:** `„.”` (`87%`), `„!”` (`9%`), `„și”` (`4%`).
   - **Alegere și lipire:** Se alege **`„.”`**. Textul acumulat devine `„Mochi a aprins LED-ul.”`.
4. **Pasul 4 (Condiția de oprire):**
   - **Fereastra de intrare:** `[„Mochi”, „a”, „aprins”, „LED”, „-ul”, „.”]`
   - **Clasamentul de ieșire:** **`<EOS>`** (marcajul special *End-of-Sequence* / Sfârșit de Secvență, `94%`).
   - **Oprire curată:** Întâlnind `<EOS>`, bucla `while` se încheie și redă promptul terminalului `klastos>`!

Reține o consecință directă pentru inginerii de sistem: **pentru a genera un răspuns de 50 de tokeni, modelul execută de fapt 50 de treceri complete prin întreaga rețea, una după alta.** Când un model pare lent pe hardware vechi, nu se luptă cu o singură formulă gigantică, ci își plimbă întregul tablou de ponderi prin memoria cache a procesorului *pentru fiecare silabă afișată*.

## 1.3 Antrenare vs. Inferență: comprimarea unei biblioteci vs. rularea numerelor înghețate

Unul dintre cele mai răspândite mituri în rândul celor care descoperă AI-ul este impresia că, atunci când îi spui unui chatbot *„Placa mea este un Orange Pi RV2”*, rețeaua neuronală își modifică sinapsele în timp real ca să „țină minte” informația.

În realitate, viața oricărui model neuronal este împărțită strict în două etape complet separate — **Antrenarea (*Training*)** și **Inferența (*Inference*)** — iar pe dispozitivul tău rulează exclusiv cea de-a doua. (Termenul **inferență** vine din latinescul *inferre*, *„a deduce / a trage o concluzie din premise existente”*: în AI, **inferența** înseamnă pur și simplu rularea înainte a unui model deja antrenat și înghețat pe un text nou pentru a deduce următorul răspuns — fără pic de învățare sau modificare a ponderilor în timpul rulării!)

| Dimensiune | Faza 1: Antrenarea (*Construirea modelului*) | Faza 2: Inferența (*Utilizarea modelului*) |
| :--- | :--- | :--- |
| **Obiectivul de bază** | Distilarea tiparelor statistice din milioane sau miliarde de fraze într-un șir de numere (**ponderi** / *weights*). | Rularea numerelor fixe înainte pe un prompt pentru a deduce următorul token. |
| **Se schimbă ponderile?** | **Da** — sunt ajustate de milioane de ori pentru a micșora eroarea de predicție (**pierderea** / *loss*). | **Niciodată** — constante `100%` doar pentru citire (*read-only*) păstrate în RAM sau flash. |
| **Matematica necesară** | Derivate parțiale, **propagarea înapoi a erorii** (*backpropagation*) și optimizatoare cu gradient. | **Doar aritmetică elementară:** înmulțiri, adunări și căutări în tabele! |
| **Hardware și durată** | Placă grafică desktop sau cluster de servere (de la minute pentru nano la luni pentru 70B). | **Rulează oriunde** — inclusiv direct pe hardware (*bare-metal*) în `klastOS` pe o placă RISC-V de `30 $`! |
| **Rezultatul produs** | Un fișier binar static de ponderi (ex. `mochi_stories.klastai`, `~350 KB`). | Generează tokeni lizibili (`„LED”`, `„-ul”`, `„.”`) direct pe ecran. |

### Cum funcționează antrenarea (explicat fără formule greoaie)

În timpul **Antrenării**, luăm o colecție bogată de texte — de pildă manuale KlastScript, notițe de Rust/C embedded și texte explicative — și transformăm fiecare propoziție în mii de **teste cu spații libere**:

- Test: `„Conectează în serie cu LED-ul o ___”` $\rightarrow$ Cuvântul real din text: **`„rezistență”`**.
- La începutul antrenării, tabelele de ponderi ale modelului conțin numere complet aleatoare. Întrebat ce urmează, modelul „nou-născut” ghicește la întâmplare `„banană”`.
- Un arbitru automat compară răspunsul cu adevărul (`„rezistență”`), măsoară eroarea și micșorează cu `0.0001` fiecare pondere care a votat pentru `„banană”`, mărind în același timp cu `0.0001` fiecare pondere care ar fi votat pentru `„rezistență”`.
- După **sute de milioane** de asemenea ajustări microscopice, gramatica, sintaxa codului, expresiile uzuale și cunoștințele domeniului se cristalizează în acele tablouri de numere — nu ca paragrafe copiate cuvânt cu cuvânt, ci ca **relații statistice comprimate** (așa cum o fotografie `.jpg` reține unde line de culoare, nu pixeli necomprimați).

În clipa în care antrenarea s-a încheiat, **aruncăm întregul schelet de calcul diferențial și textele sursă**, păstrând doar fișierul binar rezultat (`model.bin`).

> [!TIP]
> **💡 Analogie — Scrierea cărții de bucate vs. gătitul cinei din această seară**
> Privește **Antrenarea** ca pe munca unui maestru bucătar care petrece zece ani testând zece mii de variante de supă — gustând fiecare oală prea sărată, ajustând gramajul condimentelor la zecime de gram și tipărind la final o **Fișă Laminată de Rețete de 10 pagini**.
>
> **Inferența** este ceea ce faci tu diseară în bucătărie: fișa laminată nu își schimbă nicio cifră și nu refaci zece ani de experimente culinare. Citești pur și simplu proporțiile fixe de pe carton, combini ingredientele și servești masa în cinci minute.

## 1.4 De ce un model de 300 KB te învață exact aceeași mecanică precum un gigant de 70 de miliarde de parametri

În acest punct, un inginer sceptic ar putea întreba legitim: *„Modelele din cloud precum Llama-70B au 70 de miliarde de parametri și ocupă între 70 și 140 GB de memorie video. Cum mă poate învăța un Nano-Transformer de 300 kiloocteți, rulat bare-metal în klastOS, modul real în care funcționează un LLM modern?”*

Răspunsul este că **arhitectura Transformer este fractală**.

Când viitorii ingineri aeronautici învață cum funcționează un motor termic, nu încep prin a demonta un Boeing 747 de 400 de tone pe pista de decolare, ci studiază pe banc un motor secționat cu un singur cilindru. Fiecare timp fizic — admisie, compresie, aprindere, evacuare — este **100% identic**. Un avion de linie doar multiplică numărul și diametrul cilindrilor și adaugă pompe redundante.

Privește comparația arhitecturală directă dintre **Nano-Transformer-ul nostru de pe klastOS**, un model **7B de laptop** și un model **70B din centrele de date**:

| Bloc Arhitectural | Nano-Transformer klastOS (`~300 KB`) | Model LLM Local (`7B`, `~7 GB INT8`) | Model LLM de Server (`70B`, `~70 GB INT8`) |
| :--- | :--- | :--- | :--- |
| **1. Tokenizator** | Sub-cuvinte / Caractere (`512`–`1.024` tokeni) | Sub-cuvinte BPE (`32.000`–`128.000` tokeni) | Sub-cuvinte BPE (`128.000` tokeni) |
| **2. Lățime Încorporare (`d`)** | `64`–`128` coordonate / token | `4.096` coordonate / token | `8.192` coordonate / token |
| **3. Straturi Transformer** | `4` blocuri identice suprapuse | `32` blocuri identice suprapuse | `80` blocuri identice suprapuse |
| **4. Capete de Auto-Atenție** | `4` reflectoare paralele | `32` reflectoare paralele | `64` reflectoare paralele |
| **5. Aritmetica Internă** | **Produs scalar `INT8` + Softmax + FFN** | **Produs scalar `INT8`/`FP16` + Softmax + FFN** | **Produs scalar `INT8`/`FP8` + Softmax + FFN** |

Privește rândul 5: **nu apare nicio ecuație fundamentală nouă între 300 KB și 70 de miliarde de parametri.** Un model de 70B nu deblochează la stratul 47 un „modul secret de conștiință”; el doar lărgește vectorii de coordonate (`64` $\rightarrow$ `8.192`) și stivuiește `80` de copii ale *aceluiași* bloc Transformer în loc de `4`!

Mai mult, un model de `300 KB` încape integral în **memoria cache L2** (*memoria ultra-rapidă integrată direct pe pastila procesorului*) de pe **Orange Pi RV2** — sau într-o mică felie din **memoria dinamică (*heap*)** de `16 MiB` a nucleului `klastOS` pe Raspberry Pi. Astfel, poți inspecta fiecare **tensor** (*termenul standard din AI pentru un tablou multidimensional de numere — o listă 1D, un tabel 2D sau un bloc 3D*), fiecare pondere de atenție și fiecare instrucțiune fără niciun strat opac între tine și siliciu.

> [!NOTE]
> **🔍 Sub capotă — Întregul motor autoregresiv în 14 linii de Rust**
> Înainte de a parcurge codul de mai jos, reține trei termeni esențiali din `klastOS`:
> - **Rust `#![no_std]`:** Cod Rust autonom, compilat direct pentru hardware (*bare-metal*), fără biblioteca standard `std` a unui sistem de operare gazdă.
> - **`logits` (*scoruri brute*):** Tabloul de scoruri brute, nenormalizate, pe care modelul le acordă fiecărui token din vocabular înainte de transformarea lor în procente.
> - **`temp` (*Temperatura*):** Un reglaj care controlează cât de previzibilă (`temp = 0.2`) sau creativă (`temp = 1.0`) este alegerea următorului token.
>
> Dacă dăm la o parte bibliotecile Python, serverele HTTP și planificatoarele GPU, bucla principală de generare a *oricărui* Transformer — de la `300 KB` pe `klastOS` până la `70B` în cloud — arată exact ca această funcție curată în Rust `#![no_std]`:
>
> ```rust
> pub fn generate(model: &NanoTransformer, prompt: &[u16], max_steps: usize, temp: f32) {
>     let mut tokens: Vec<u16> = prompt.to_vec();
>     for _step in 0..max_steps {
>         // 1. Trecere inainte: calcule read-only peste ponderile inghetate
>         let logits: &[f32] = model.forward(&tokens);
>         // 2. Transformam scorurile brute in alegerea urmatorului token
>         let next_id: u16 = sample_from_logits(logits, temp);
>         if next_id == EOS_TOKEN_ID {
>             break;
>         }
>         print_token(model.vocab_piece(next_id));
>         tokens.push(next_id); // 3. Feedback autoregresiv la coada contextului!
>     }
> }
> ```
> Restul Părții I deschide pe rând aceste 14 linii, nivel cu nivel, sprijinit de două capitole de matematică:
> - **Capitolul 2** reîmprospătează cele șase unelte de matematică de liceu pe care se bazează toate capitolele următoare — funcțiile liniare, vectorii și produsul scalar, matricile, `e^x` și `ln x`, rotațiile cu sinus și cosinus și derivatele cu regula lanțului.
> - **Capitolul 3** coboară la nivelul unui singur **neuron artificial** (`w·x + b`), explică ponderile, pragurile, funcțiile de activare și funcția de pierdere și arată în aproximativ 60 de linii de Rust cum învață o rețea prin coborâre pe gradient (*Gradient Descent*) și retropropagarea erorii (*Backpropagation*).
> - **Capitolul 4** deschide `prompt` și poarta de intrare din `model.forward()` (**Tokenizarea și Încorporările Vectoriale** / *Embeddings*).
> - **Capitolul 5** explorează inima lui `model.forward()` (**Auto-Atenția / *Self-Attention*: `Query`, `Key` și `Value`**).
> - **Capitolul 6** deschide `sample_from_logits(logits, temp)` și comprimă `&NanoTransformer` de `4×` prin **Cuantizare `INT8`**.
> - **Capitolul 7** accelerează bucla internă de înmulțire-adunare (*produsul scalar*) de `32×` în hardware cu unitatea **RISC-V Vector (`RVV 1.0`) pe 256 biți de pe Orange Pi RV2**.
> - **Capitolul 8** combină aceste unelte de liceu în matematica aplicată a modelelor reale — măsurile de similaritate, `RMSNorm`, Softmax, entropia încrucișată și perplexitatea, `RoPE` și aritmetica cuantizării `INT8`.
