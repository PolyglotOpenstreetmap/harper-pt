# Harper em português: instalar e usar

O Harper verifica a ortografia e a gramática no próprio computador e não envia o texto a ninguém. Oficialmente só
conhece o inglês. Este módulo acrescenta o português. As palavras vêm do
[VERO](http://pt-br.libreoffice.org/projetos/projeto-vero-verificador-ortografico/), no caso do Brasil, e do
[Projecto Natura](http://natura.di.uminho.pt), no caso de Portugal. As regras são deste projeto.

Esta é uma versão inicial e não oficial. Nem o VERO, nem o Projecto Natura, nem o Harper a verificaram.

## Brasil ou Portugal?

O módulo tem os dois dicionários e usa um de cada vez. **Se nada for escolhido, usa o do Brasil.** Para o português
europeu, escolha `pt-PT`; é também a grafia mais próxima da de Angola, Moçambique e dos outros países que falam português.

Os dois dicionários seguem o Acordo Ortográfico de 1990. *Acção* e *idéia* são, portanto, assinaladas como erros.
Uma palavra que só está certa no outro país é assinalada com essa explicação: *económico* no Brasil, *econômico* em
Portugal.

## O que o módulo verifica?

- **Ortografia**, incluindo verbos com pronome: *dar-lhe-ia* e *fazê-lo* estão certos, *fazer-lo* não.
- **Crase** onde não pode haver: *à partir de*, *à ele*, *à pé*.
- **Verbos**: *a gente vamos*, *houveram problemas*, *fazem dois anos que*, *para mim fazer*, *tinha chego*.
- **Contrações**: *em o*, *de ele*, *por a*.
- **Palavras que se confundem**: *mas* e *mais*, *mal* e *mau*, *porque*, *por que*, *por quê* e *porquê*,
  *a dois anos atrás*.
- **Expressões fixas**: *afim de*, *encima de*, *entre eu e você*, *a grosso modo*, *perca de tempo* e outras.
- **Espaços e maiúsculas**: palavras repetidas, espaços junto à pontuação e às unidades, minúscula no início da frase,
  meses com maiúscula numa data.

Cada regra pode ser desligada separadamente.

O módulo está longe de encontrar todos os erros. É cauteloso: prefere calar-se a corrigir o que está certo. Por isso não
diz nada, por exemplo, quando *falta* uma crase.

## O que é preciso?

1. O ficheiro (arquivo) `harper-pt.wasm`, da página Releases deste projeto.
2. Um Harper capaz de carregar módulos de língua. O Harper oficial ainda não é. Os programas que são (`harper-ls` para
   editores e `harper-cli` para a linha de comandos, em Linux e Windows) estão nas
   [releases do harper-sk](https://github.com/sk-spell/harper-sk/releases), com um nome que começa por `tools-v`. Não
   trazem o eslovaco e servem para qualquer módulo de língua. Também se podem compilar a partir de
   [Dronakurl/harper](https://github.com/Dronakurl/harper/tree/feature/language-plugins).

Ainda não há extensões prontas para Firefox, Thunderbird e Chrome com o português.

## Instalar

Extraia `harper-cli` e `harper-ls` para uma pasta que esteja no PATH e instale o módulo:

    harper-cli plugin install harper-pt.wasm
    harper-cli plugin list

O segundo comando mostra `pt Português`. Para verificar um texto, do Brasil ou de Portugal:

    harper-cli lint --language pt texto.txt
    harper-cli lint --language pt-PT texto.txt

## Editores

Qualquer editor que trabalhe com um servidor de linguagem pode usar o `harper-ls`. O `harper-ls` reconhece a língua de um
documento com dez palavras ou mais. Os textos mais curtos são verificados na língua de `fallbackLanguage`, que é o inglês
se não indicar `pt`:

    { "harper-ls": { "language": "auto", "fallbackLanguage": "pt" } }

O módulo reconhece o português, mas não de que país é. Para o português europeu, acrescente o dialeto:

    { "harper-ls": { "language": "auto", "fallbackLanguage": "pt", "dialect": "pt-PT" } }

No Kate, isto vai em Configurações, Configurar o Kate, Cliente LSP, Configurações do servidor do usuário, em `"settings"`
do servidor `harper-ls` (comando `["harper-ls", "--stdio"]`).

## Remover

    harper-cli plugin remove pt

## Erros e sugestões

- Falta uma palavra ou há uma errada no dicionário: comunique ao [VERO](http://pt-br.libreoffice.org/projetos/projeto-vero-verificador-ortografico/)
  (Brasil) ou ao [Projecto Natura](http://natura.di.uminho.pt) (Portugal), porque é lá que os dicionários são mantidos.
- Uma frase certa é assinalada, falta uma regra ou algo não funciona: comunique a este projeto, com a frase inteira.
