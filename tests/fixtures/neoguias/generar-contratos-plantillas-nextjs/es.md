---
title: "Cómo generar contratos en Word y PDF desde plantillas con Next.js"
slug: generar-contratos-plantillas-nextjs
description: "Genera con Next.js, docxtemplater y Gotenberg las hojas de encargo y los requerimientos de pago de un despacho en Word y en PDF a partir de plantillas."
date: 2026-12-07
category: nextjs
tags: [react]
author: neeonez
draft: false
---

En este tutorial vamos a ver cómo **generar contratos en Word y PDF desde plantillas con Next.js**. Partiremos de una plantilla de Word con huecos como `{clientName}` o `{fees}`, la rellenaremos con los datos de la base de datos y la convertiremos en PDF, de modo que el documento salga listo para firmar o para enviar sin que nadie copie y pegue datos a mano.

El ejemplo continúa el software de Arcos Abogados, el despacho de Sevilla que nos inventamos para llevar sus expedientes y sus plazos procesales. Desde la ficha de cada expediente se podrán generar dos documentos, la hoja de encargo profesional que firma el cliente al contratar al despacho y el requerimiento extrajudicial con el que se reclama una deuda antes de ir al juzgado. Las plantillas las rellenará [docxtemplater](https://docxtemplater.com/) y los PDF los creará [Gotenberg](https://gotenberg.dev/), un servicio que convierte documentos con LibreOffice dentro de un contenedor de Docker.

Los documentos de [Crowd Legal](https://crowd.legal), la plataforma que he creado para despachos que llevan litigios, salen de plantillas guardadas como bloques en la base de datos, y el PDF se genera a partir de HTML. Así se pueden reutilizar cláusulas entre modelos, a cambio de que las plantillas se editen dentro de la aplicación. Con el enfoque de este tutorial, el despacho sigue escribiendo sus modelos en Word y no hace falta construir ningún editor.

## Introducción

En un despacho, la mayor parte de los documentos se parecen mucho entre sí. Una hoja de encargo cambia el cliente, el asunto y los honorarios, y el resto del texto es el mismo de un encargo a otro. Rellenarlos a mano es lento y, peor aún, propicia errores como un NIF de otro cliente o una cantidad que no cuadra con la de la factura.

Las plantillas resuelven el problema con una idea sencilla. El despacho escribe el documento en Word como siempre, pero en lugar del nombre del cliente pone `{clientName}`, y la aplicación sustituye cada variable por su valor. La plantilla sigue siendo un archivo de Word normal, así que cualquier abogado puede cambiar la redacción sin tocar una línea de código.

Al terminar, la ficha de cada expediente tendrá un formulario para generar los documentos y la lista de los que ya se han generado, cada uno descargable en Word y en PDF.

![Ficha de un expediente con el formulario para generar documentos y la lista de documentos en Word y PDF](/images/posts/generar-contratos-plantillas-nextjs/ficha-documentos.webp)

Para seguir el tutorial te vendrá bien tener algunos conocimientos previos:

- **El proyecto de partida**: este tutorial continúa el software para despachos que construimos con Next.js, Prisma y Server Actions.
- **Docker**: el [tutorial de Docker](/tutorial-docker/), porque Gotenberg se ejecuta en un contenedor.
- **React**: el [tutorial de introducción a React](/tutorial-react/) y [cómo crear una aplicación con React usando Hooks](/tutorial-react-hooks/).

::: if-published post="crear-software-despachos-abogados-nextjs"
Si no lo has seguido, empieza por [cómo crear un software para despachos de abogados con Next.js](/crear-software-despachos-abogados-nextjs/), donde están los expedientes, los clientes y el cómputo de los plazos.
:::

::: if-published post="generar-contratos-plantillas-laravel"
Si trabajas con PHP, tienes el mismo módulo hecho con Laravel en [cómo generar contratos en Word y PDF desde plantillas con Laravel](/generar-contratos-plantillas-laravel/).
:::

El [código completo del proyecto está en GitHub](https://github.com/neoguias/tutorial-contratos-plantillas-nextjs).

## Qué tiene que decir cada documento

Antes de escribir las plantillas conviene saber qué debe llevar cada documento, porque no lo decidimos nosotros.

La **hoja de encargo** es la forma en que el abogado informa al cliente antes de empezar a trabajar. El Estatuto General de la Abogacía Española dice que esa información se dará preferentemente mediante hojas de encargo ([art. 27](https://www.boe.es/buscar/act.php?id=BOE-A-2021-4568#a2-9)), y su [art. 48](https://www.boe.es/buscar/act.php?id=BOE-A-2021-4568#a4-10) enumera lo que tiene que contar:

- **Quién trabaja en el asunto**: el nombre del abogado, su Colegio y su número de colegiación, y los datos del despacho, con su denominación, su código de identificación fiscal, su sede y un medio de contacto electrónico.
- **La viabilidad del asunto**: el abogado debe informar de las posibilidades del asunto y de las vías alternativas.
- **Los honorarios y los costes**: lo que cobrará el despacho y las consecuencias de una posible condena en costas, con su cuantía aproximada.

Los honorarios llevan el IVA del tipo general, que es del 21 % ([art. 90 de la Ley del IVA](https://www.boe.es/buscar/act.php?id=BOE-A-1992-28740#a90)).

El **requerimiento extrajudicial de pago** es la carta con la que se reclama una deuda antes de demandar. Además de dar una última oportunidad al deudor, tiene un efecto jurídico. Desde que el acreedor exige el pago, aunque sea fuera del juzgado, el deudor incurre en mora ([art. 1100 del Código Civil](https://www.boe.es/buscar/act.php?id=BOE-A-1889-4763#art1100)), y desde entonces debe además los intereses, que a falta de pacto son los legales ([art. 1108](https://www.boe.es/buscar/act.php?id=BOE-A-1889-4763#art1108)).

## Prepara el proyecto

Partiremos del proyecto del software para despachos. Clona su repositorio, si no lo tienes ya:

```bash
git clone https://github.com/neoguias/tutorial-software-despachos-nextjs.git despacho
cd despacho
npm install
```

### Instala docxtemplater

Necesitaremos dos librerías nuevas:

- **docxtemplater**: lee un `.docx`, busca las variables entre llaves y las sustituye por los valores que le pasas. También entiende condiciones y bucles, que usaremos para la provisión de fondos.
- **PizZip**: un archivo `.docx` es en realidad un ZIP con varios XML dentro, y PizZip es el que lo abre y lo vuelve a cerrar para docxtemplater.

Instálalas:

```bash
npm install docxtemplater pizzip
```

Si después de instalarlas Vitest no arranca y se queja de `rolldown-binding`, borra `node_modules` y `package-lock.json` y ejecuta `npm install` de nuevo. A npm se le caen los binarios de Rolldown del `package-lock.json` al añadir dependencias, y a mí me volvió a pasar justo con estas dos.

### Arranca Gotenberg

Gotenberg es una API que recibe documentos y devuelve PDF. Por dentro usa LibreOffice para los documentos de Word y Chromium para el HTML, y viene empaquetado en una imagen de Docker, así que no tienes que instalar LibreOffice en tu equipo ni en el servidor. Crea un archivo `compose.yaml` en la raíz del proyecto:

```yaml
name: neoguias_contracts_nextjs

services:
  gotenberg:
    image: gotenberg/gotenberg:8
    ports:
      - '127.0.0.1:3402:3000'
```

El puerto 3000 de Gotenberg queda publicado como el 3402 de tu equipo, para que no choque con el de Next.js. Arráncalo:

```bash
docker compose up -d
```

Añade la dirección de Gotenberg al archivo `.env`:

```ini
GOTENBERG_URL="http://localhost:3402"
```

Puedes comprobar que responde abriendo `http://localhost:3402/health`, que devuelve el estado de LibreOffice y de Chromium.

## Amplía el esquema

Los documentos necesitan algunos datos que el proyecto aún no guardaba, como el número de colegiación del abogado y el domicilio del cliente. En `prisma/schema.prisma`, añade el campo `barNumber` al abogado:

```prisma
model Lawyer {
  id        Int      @id @default(autoincrement())
  name      String
  email     String   @unique
  barNumber String   @default("")
  matters   Matter[]
}
```

Añade `address` al cliente, después de `taxId`:

```prisma
  address   String?
```

Y crea el modelo de los documentos generados, sin olvidar la relación `documents Document[]` en el modelo `Matter`:

```prisma
model Document {
  id        Int      @id @default(autoincrement())
  matter    Matter   @relation(fields: [matterId], references: [id], onDelete: Cascade)
  matterId  Int
  kind      String
  data      String
  docxPath  String
  pdfPath   String?
  createdAt DateTime @default(now())

  @@index([matterId, createdAt])
}
```

Los archivos de cada documento viven en la carpeta `storage/documents`, y la tabla guarda solo sus rutas en `docxPath` y `pdfPath`. Guardar también los datos con los que se rellenó, en el campo `data`, permite saber más adelante qué honorarios o qué cantidad ponía, aunque el expediente haya cambiado desde entonces. Crea la migración y vuelve a generar el cliente de Prisma:

```bash
npx prisma migrate dev --name documents
npx prisma generate
```

En el repositorio, el seed ya trae los números de colegiación de los abogados y los domicilios de los clientes, y el formulario de clientes pide el domicilio. Los datos del despacho que salen en los documentos, como su CIF y su dirección, son tan inventados como el propio despacho y van en `lib/firm.ts`:

```ts
export const FIRM_TAX_ID = 'B00000000'
export const FIRM_ADDRESS = 'Plaza de los Letrados 7, 41004 Sevilla'
export const BAR = 'Ilustre Colegio de Abogados de Sevilla'
```

## Escribe las plantillas

Las plantillas van en una carpeta `templates` en la raíz del proyecto. Las del repositorio son `hoja-de-encargo.docx` y `requerimiento-de-pago.docx`, y puedes abrirlas con Word o con LibreOffice para cambiar la redacción, los estilos o el formato del papel. El texto de la hoja de encargo, párrafo a párrafo, es este:

```text
{firmName} · {firmAddress} · CIF {firmTaxId}

Hoja de encargo profesional

En {city}, a {date}.

Reunidos

De una parte, {clientName}, con NIF {clientTaxId} y domicilio en {clientAddress}, en adelante el cliente.

De otra parte, {lawyerName}, con número de colegiación {lawyerBarNumber} del {lawyerBar}, que actúa en nombre de {firmName}, con CIF {firmTaxId}, domicilio profesional en {firmAddress} y correo electrónico {lawyerEmail}, en adelante el despacho.

1. Objeto del encargo

El cliente encarga al despacho la dirección letrada del asunto {matterReference}, «{matterTitle}», que se tramita como {procedure}{#court} ante el {court}{/court}{#caseNumber}, con número de autos {caseNumber}{/caseNumber}.

{services}

El cliente declara que el despacho le ha informado de la viabilidad del asunto y de las vías alternativas para resolverlo.

2. Honorarios

Los honorarios por el encargo descrito son de {fees}, más el IVA del 21 % ({feesVat}), lo que hace un total de {feesTotal}.

3. Provisión de fondos

{#retainer}A la firma de esta hoja de encargo, el cliente entregará una provisión de fondos de {retainer}, que se descontará de la factura final.{/retainer}{^retainer}El despacho no solicita provisión de fondos para este encargo.{/retainer}

4. Gastos no incluidos

Los honorarios no incluyen los derechos del procurador, las tasas, los honorarios de peritos ni otros gastos que exija el procedimiento, que se facturarán aparte con su justificante.

5. Condena en costas

El despacho informa al cliente de que, si fuera condenado en costas, tendría que pagar los honorarios del abogado y los derechos del procurador de la parte contraria. Para este asunto se estiman en {estimatedCosts} aproximadamente.

6. Información al cliente

Esta hoja de encargo recoge la información que exigen los artículos 27 y 48 del Estatuto General de la Abogacía Española, aprobado por el Real Decreto 135/2021. El despacho informará al cliente del estado del asunto y le entregará copia de los escritos y resoluciones que lo requieran.

El cliente

{clientName}

El despacho

{lawyerName}
```

Las variables simples, como `{clientName}`, se sustituyen por su valor. Las que empiezan por `#` abren una sección que acaba en la variable con `/`, y docxtemplater solo la escribe si el valor no está vacío. Así, `{#court} ante el {court}{/court}` omite la mención del juzgado en los asuntos que aún no han llegado a los tribunales. Con `^` la condición se invierte, y por eso la provisión de fondos tiene dos frases y solo sale una de ellas.

Al escribir una variable en Word, tecléala entera de una vez. Si la corriges a medias, Word puede partirla en varios fragmentos de formato distintos, y aunque docxtemplater suele recomponerlos, una llave suelta acaba en un error al generar el documento.

La plantilla del requerimiento sigue la misma idea, con los datos del deudor y de la deuda:

```text
{firmName} · {firmAddress} · {lawyerEmail}

En {city}, a {date}.

{debtorName}

{debtorAddress}

Requerimiento extrajudicial de pago

Me dirijo a ustedes en nombre de {clientName}, con NIF {clientTaxId}, en relación con {concept}.

A la fecha de esta carta, nuestro cliente no ha recibido el pago de {amount}, cantidad vencida y exigible.

Por medio de este escrito les requiero para que, en el plazo de {paymentDays} días naturales desde su recepción, ingresen esa cantidad en la cuenta {paymentAccount}, de la que es titular nuestro cliente.

Les advierto de que, si transcurrido ese plazo no se ha producido el pago, nuestro cliente ejercitará las acciones judiciales que le corresponden para reclamar la deuda, sus intereses y las costas. Desde la recepción de este requerimiento quedan constituidos en mora, conforme a los artículos 1100 y 1108 del Código Civil, y la deuda devenga el interés legal del dinero.

Atentamente,

{lawyerName}

Número de colegiación {lawyerBarNumber} del {lawyerBar}
```

## Rellena las plantillas

La lista de plantillas la necesitará también el formulario del navegador, y `lib/documents.ts` usa cosas que solo hay en Node, así que la lista va en un archivo propio. Crea `lib/templates.ts`, con una entrada por plantilla que apunta a su `.docx` de la carpeta `templates`:

```ts
export const TEMPLATES = {
  engagement: { title: 'Hoja de encargo profesional', name: 'la hoja de encargo', file: 'hoja-de-encargo.docx' },
  payment_demand: { title: 'Requerimiento extrajudicial de pago', name: 'el requerimiento de pago', file: 'requerimiento-de-pago.docx' },
} as const

export type TemplateKind = keyof typeof TEMPLATES
```

El resto va en `lib/documents.ts`, empezando por los datos que comparten las dos plantillas, que son los del despacho, el abogado, el cliente y el asunto:

```ts
function commonData(matter: MatterWithParties, date: string) {
  return {
    firmName: FIRM,
    firmTaxId: FIRM_TAX_ID,
    firmAddress: FIRM_ADDRESS,
    city: LOCALITY,
    date: longDateLabel(date),
    lawyerName: matter.lawyer.name,
    lawyerEmail: matter.lawyer.email,
    lawyerBarNumber: matter.lawyer.barNumber,
    lawyerBar: BAR,
    clientName: matter.client.name,
    clientTaxId: matter.client.taxId ?? '',
    clientAddress: matter.client.address ?? '',
    matterReference: matter.reference,
    matterTitle: matter.title,
    procedure: label(PROCEDURES, matter.procedure).toLowerCase(),
    court: matter.court ?? '',
    caseNumber: matter.caseNumber ?? '',
  }
}
```

### Calcula los importes

Cada plantilla recibe sus datos ya escritos como tienen que salir en el documento. La plantilla no sabe formatear un número, así que las cantidades le llegan como `1.500,00 €` y el IVA viene calculado y redondeado al céntimo:

```ts
export const VAT_RATE = 0.21
```

`VAT_RATE` es el tipo general que vimos al principio, el que corresponde a los servicios de un abogado. La función `templateData()` lo usa para calcular el IVA de los honorarios:

```ts
export function templateData(kind: TemplateKind, matter: MatterWithParties, input: EngagementInput | PaymentDemandInput, date = today()): Record<string, string> {
  if (kind === 'engagement') {
    const { services, fees, retainer, estimatedCosts } = input as EngagementInput
    const vat = Math.round(fees * VAT_RATE * 100) / 100

    return {
      ...commonData(matter, date),
      services,
      fees: euroLabel(fees),
      feesVat: euroLabel(vat),
      feesTotal: euroLabel(fees + vat),
      retainer: retainer ? euroLabel(retainer) : '',
      estimatedCosts: euroLabel(estimatedCosts),
    }
  }

  const { debtorName, debtorAddress, concept, amount, paymentDays, paymentAccount } = input as PaymentDemandInput

  return {
    ...commonData(matter, date),
    debtorName,
    debtorAddress,
    concept,
    amount: euroLabel(amount),
    paymentDays: String(paymentDays),
    paymentAccount,
  }
}
```

Cuando no hay provisión de fondos, la variable `retainer` llega vacía. Es lo que hace que en la plantilla salga la frase de `{^retainer}` en lugar de la otra.

### Genera el Word

Rellenar la plantilla son pocas líneas. PizZip abre el `.docx`, docxtemplater sustituye las variables y devuelve el archivo nuevo:

```ts
export async function renderDocx(file: string, data: Record<string, string>): Promise<Buffer> {
  const template = await readFile(path.join(process.cwd(), 'templates', file))

  const document = new Docxtemplater(new PizZip(template), {
    paragraphLoop: true,
    linebreaks: true,
    nullGetter(part) {
      throw new Error(`La plantilla ${file} usa la variable «${part.value}», que no tiene valor.`)
    },
  })

  document.render(data)

  return document.toBuffer()
}
```

La opción `nullGetter` decide qué hacer cuando la plantilla usa una variable que no está en los datos. Por defecto docxtemplater escribe la palabra «undefined» en su lugar, y en un documento que alguien va a firmar prefiero que falle a que salga eso. Con `linebreaks`, los saltos de línea de un campo de texto largo, como la descripción de los servicios, se convierten en saltos de línea de Word.

### Convierte el Word en PDF

Gotenberg convierte un documento con una sola petición. Su ruta `/forms/libreoffice/convert` recibe el archivo en un formulario multipart y responde con el PDF:

```ts
export async function convertToPdf(docx: Buffer, filename: string): Promise<Buffer> {
  const form = new FormData()
  form.append('files', new Blob([new Uint8Array(docx)]), filename)

  const response = await fetch(`${process.env.GOTENBERG_URL ?? 'http://localhost:3402'}/forms/libreoffice/convert`, {
    method: 'POST',
    body: form,
    signal: AbortSignal.timeout(30_000),
  })

  if (!response.ok) {
    throw new Error(`Gotenberg ha respondido ${response.status}.`)
  }

  return Buffer.from(await response.arrayBuffer())
}
```

Node.js trae `fetch`, `FormData` y `Blob` de serie, así que no hace falta ninguna librería para llamar a Gotenberg. El `AbortSignal.timeout` evita que una conversión colgada deje la petición esperando para siempre.

### Guarda los documentos

Los documentos se guardan en `storage/documents`, una carpeta por expediente, fuera de `public`. Así no se pueden descargar sin pasar por la aplicación, que es la que algún día comprobará quién los pide. Añade `/storage` al `.gitignore` y define la carpeta:

```ts
export const DOCUMENTS_DIR = path.join(process.cwd(), 'storage', 'documents')
```

La primera versión leía la carpeta de una variable de entorno, y al compilar Turbopack avisaba de que el acceso dinámico al disco le obligaba a incluir todo el proyecto en el servidor. Con una ruta fija bajo `process.cwd()` sabe qué carpeta se usa y el aviso desaparece.

La función que lo junta todo genera el Word, lo guarda y, si Gotenberg responde, guarda también el PDF:

```ts
export async function generateDocument(matterId: number, kind: TemplateKind, input: EngagementInput | PaymentDemandInput) {
  const matter = await db.matter.findUniqueOrThrow({ where: { id: matterId }, include: { client: true, lawyer: true } })
  const docx = await renderDocx(TEMPLATES[kind].file, templateData(kind, matter, input))

  const document = await db.document.create({ data: { matterId, kind, data: JSON.stringify(input), docxPath: '' } })
  const name = `${matter.reference.replace('/', '-')}-${TEMPLATES[kind].file.replace('.docx', '')}-${document.id}`
  const dir = path.join(DOCUMENTS_DIR, String(matterId))
  await mkdir(dir, { recursive: true })

  const docxPath = path.join(String(matterId), `${name}.docx`)
  await writeFile(path.join(DOCUMENTS_DIR, docxPath), docx)

  let pdfPath: string | null = null
  let pdfError: string | null = null

  try {
    const pdf = await convertToPdf(docx, `${name}.docx`)
    pdfPath = path.join(String(matterId), `${name}.pdf`)
    await writeFile(path.join(DOCUMENTS_DIR, pdfPath), pdf)
  } catch (error) {
    pdfError = error instanceof Error ? error.message : String(error)
  }

  return { document: await db.document.update({ where: { id: document.id }, data: { docxPath, pdfPath } }), pdfError }
}
```

Si Gotenberg está parado, el documento se queda solo en Word y la función devuelve el motivo. Un PDF que falta se puede generar después, y no tiene sentido perder el documento entero por eso.

## Valida los datos de cada documento

Cada plantilla tiene su propio esquema en `lib/validation.ts`. El de la hoja de encargo pide los servicios, los honorarios y las costas estimadas, y deja la provisión de fondos como opcional:

```ts
const euros = (message: string) => z.coerce.number({ error: message }).positive(message).multipleOf(0.01, 'Pon como mucho dos decimales.')

export const engagementSchema = z.object({
  services: z.string().trim().min(1, 'Describe los servicios que incluye el encargo.').max(2000),
  fees: euros('Rellena los honorarios.'),
  retainer: z.preprocess((value) => (value === '' ? 0 : value), z.coerce.number().min(0).multipleOf(0.01, 'Pon como mucho dos decimales.')),
  estimatedCosts: euros('Rellena las costas estimadas.'),
})
```

La función `euros` comprueba que una cantidad en euros no tenga más precisión que los céntimos, y la usan los honorarios y las costas estimadas. La provisión de fondos lleva su propia regla porque, cuando no hay provisión, el campo llega vacío y se guarda como cero.

En el requerimiento hay un campo delicado, la cuenta en la que el deudor tiene que pagar. Un IBAN mal copiado manda el dinero a otra cuenta o hace que la transferencia se devuelva, así que además del formato comprobamos sus dígitos de control:

```ts
export function validIban(iban: string): boolean {
  const digits = (iban.slice(4) + iban.slice(0, 4)).replace(/[A-Z]/g, (letter) => String(letter.charCodeAt(0) - 55))

  return [...digits].reduce((rest, digit) => (rest * 10 + Number(digit)) % 97, 0) === 1
}
```

`validIban()` pasa los cuatro primeros caracteres al final y cambia cada letra por un número, de modo que la A vale 10, la B vale 11 y así sucesivamente. Ese número tiene más cifras de las que caben en un `Number`, así que se divide entre 97 cifra a cifra con `reduce()`, guardando en cada paso solo el resto.

Los dígitos de control de un IBAN se calculan para que esa operación dé siempre 1 de resto, de modo que casi cualquier error al copiarlo, como una cifra cambiada o dos cifras intercambiadas, hace que la cuenta no cuadre. El esquema del requerimiento acepta un IBAN español con o sin espacios, lo comprueba con esa función y lo guarda agrupado de cuatro en cuatro, como se escribe en una carta:

```ts
export const paymentDemandSchema = z.object({
  debtorName: z.string().trim().min(1, 'Rellena el nombre del deudor.').max(160),
  debtorAddress: z.string().trim().min(1, 'Rellena la dirección del deudor.').max(200),
  concept: z.string().trim().min(1, 'Rellena el concepto de la deuda.').max(300),
  amount: euros('Rellena la cantidad que se reclama.'),
  paymentDays: z.coerce.number().int().min(1, 'El plazo tiene que ser de un día como mínimo.').max(90, 'El plazo no puede pasar de 90 días.'),
  paymentAccount: z.string().trim().transform((value) => value.replace(/\s+/g, '').toUpperCase())
    .refine((value) => /^ES\d{22}$/.test(value), 'El IBAN tiene que ser español, de 24 caracteres y empezar por ES.')
    .refine(validIban, 'Los dígitos de control del IBAN no cuadran. Revisa que esté bien copiado.')
    .transform((value) => value.replace(/(.{4})/g, '$1 ').trim()),
})
```

## Genera los documentos desde la ficha

Con todo lo anterior, la Server Action que genera un documento solo tiene que validar el formulario según la plantilla elegida y llamar a `generateDocument`. Añádela a `app/actions.ts`:

```ts
export async function createDocument(matterId: number, _state: FormState, formData: FormData): Promise<FormState> {
  const values = Object.fromEntries(formData) as Record<string, string>
  const kind = values.kind as TemplateKind
  if (!(kind in TEMPLATES)) {
    return { errors: { kind: ['Elige una plantilla de la lista.'] }, values }
  }

  const parsed = (kind === 'engagement' ? engagementSchema : paymentDemandSchema).safeParse(values)
  if (!parsed.success) {
    return { errors: fieldErrors(parsed.error), values }
  }

  const { pdfError } = await generateDocument(matterId, kind, parsed.data)

  refresh()

  return {
    errors: {},
    message: pdfError
      ? `Se ha generado ${TEMPLATES[kind].name} en Word, pero no el PDF (${pdfError}). ¿Está arrancado Gotenberg?`
      : `Se ha generado ${TEMPLATES[kind].name} en Word y en PDF.`,
  }
}
```

Sin Gotenberg, el documento sale igual en Word y el mensaje avisa de que falta el PDF, con el motivo que ha devuelto `generateDocument`.

### Crea el formulario

El formulario, en `app/expedientes/[id]/document-form.tsx`, cambia sus campos según la plantilla elegida. Tiene un detalle que conviene explicar. El desplegable de la plantilla está fuera del `<form>` y la plantilla elegida viaja en un campo oculto:

```tsx
<label className="block text-sm">Plantilla
  <select value={kind} onChange={(e) => setKind(e.target.value as TemplateKind)} className={input}>
    {Object.entries(TEMPLATES).map(([value, template]) => <option key={value} value={value}>{template.title}</option>)}
  </select>
</label>

<form action={action}>
  <input type="hidden" name="kind" value={kind} />
  <FieldError messages={state.errors.kind} />
```

La primera versión tenía el desplegable dentro del formulario, con su `name`. Funcionaba hasta que el servidor devolvía un error. React reinicia el formulario cada vez que termina la acción, y un `<select>` controlado vuelve a su primera opción aunque su valor no haya cambiado. Los campos seguían siendo los del requerimiento, pero el formulario enviaba la hoja de encargo, y como los errores eran de campos que no estaban en pantalla, parecía que el botón no hacía nada. Fuera del formulario el reinicio no lo alcanza, y el campo oculto mantiene su valor.

Debajo van los campos de cada plantilla. Los del requerimiento, por ejemplo, son estos:

```tsx
<p className="mt-3 text-xs text-slate-500">En nombre de {clientName}</p>
<label className="mt-2 block text-sm">Deudor
  <input name="debtorName" defaultValue={values.debtorName} className={input} />
  <FieldError messages={state.errors.debtorName} />
</label>
<label className="mt-3 block text-sm">Dirección del deudor
  <input name="debtorAddress" defaultValue={values.debtorAddress} className={input} />
  <FieldError messages={state.errors.debtorAddress} />
</label>
<label className="mt-3 block text-sm">Concepto de la deuda
  <input name="concept" defaultValue={values.concept} placeholder="las facturas 2026/118 y 2026/131" className={input} />
  <FieldError messages={state.errors.concept} />
</label>
```

En el repositorio tienes el formulario completo. En la captura, el IBAN tiene un dígito cambiado y el formulario no deja generar el requerimiento.

![Formulario del requerimiento extrajudicial de pago con el error de los dígitos de control del IBAN](/images/posts/generar-contratos-plantillas-nextjs/requerimiento-iban.webp)

### Lista y descarga los documentos

En la ficha del expediente, en `app/expedientes/[id]/page.tsx`, la consulta trae también los documentos del expediente, del más reciente al más antiguo:

```tsx
include: {
  client: true,
  lawyer: true,
  deadlines: { orderBy: { dueOn: 'asc' } },
  documents: { orderBy: { createdAt: 'desc' } },
},
```

Cada documento se lista con sus enlaces de descarga, y el formulario va debajo del de los plazos:

```tsx
{matter.documents.map((document) => (
  <li key={document.id} className="flex items-center gap-3 px-4 py-3 text-sm">
    <div className="min-w-0 flex-1">
      <div className="font-medium">{TEMPLATES[document.kind as TemplateKind].title}</div>
      <div className="text-xs text-slate-500">Generado el {dayLabel(today(document.createdAt))}</div>
    </div>
    <a href={`/documentos/${document.id}/docx`} className="rounded border border-slate-300 px-2 py-1 text-xs hover:bg-slate-50">Word</a>
    {document.pdfPath && (
      <a href={`/documentos/${document.id}/pdf`} className="rounded border border-slate-300 px-2 py-1 text-xs hover:bg-slate-50">PDF</a>
    )}
  </li>
))}
```

Los enlaces apuntan a un Route Handler que lee el archivo de `storage` y lo devuelve con el tipo y el nombre de descarga correctos. Crea `app/documentos/[id]/[format]/route.ts`:

```ts
import { readFile } from 'node:fs/promises'
import path from 'node:path'
import { db } from '@/lib/db'
import { DOCUMENTS_DIR } from '@/lib/documents'

const TYPES = {
  docx: 'application/vnd.openxmlformats-officedocument.wordprocessingml.document',
  pdf: 'application/pdf',
} as const

export async function GET(_request: Request, { params }: { params: Promise<{ id: string; format: string }> }) {
  const { id, format } = await params
  const document = await db.document.findUnique({ where: { id: Number(id) } })
  const file = format === 'pdf' ? document?.pdfPath : format === 'docx' ? document?.docxPath : null

  if (!file) {
    return new Response('No existe ese documento.', { status: 404 })
  }

  const content = await readFile(path.join(DOCUMENTS_DIR, file))

  return new Response(content, {
    headers: {
      'Content-Type': TYPES[format as keyof typeof TYPES],
      'Content-Disposition': `attachment; filename="${path.basename(file)}"`,
    },
  })
}
```

Cuando la aplicación tenga usuarios, `GET` será el sitio donde comprobar que la persona que descarga el documento trabaja en el despacho.

En el PDF de la hoja de encargo aparecen los datos del expediente, los importes calculados y los párrafos que dependen de cada caso.

![Primera página del PDF de una hoja de encargo profesional generada desde la plantilla de Word](/images/posts/generar-contratos-plantillas-nextjs/hoja-de-encargo-pdf.webp)

## Prueba las plantillas

Las plantillas se prueban sin navegador, en `tests/documents.test.ts`. Para leer el texto de un `.docx` generado basta con abrirlo con PizZip y quitar las etiquetas del XML:

```ts
function textOf(docx: Buffer): string {
  return new PizZip(docx).file('word/document.xml')!.asText().replace(/<[^>]+>/g, '')
}
```

Con eso, un test comprueba que la hoja de encargo sale completa y que no queda ninguna llave suelta:

```ts
it('se rellenan sin que quede ninguna variable', async () => {
  const text = textOf(await renderDocx('hoja-de-encargo.docx', templateData('engagement', matter, engagement, '2026-11-28')))

  expect(text).toContain('De una parte, Talleres Giralda, S.L., con NIF B00000001')
  expect(text).toContain('ante el Juzgado de Primera Instancia n.º 11 de Sevilla, con número de autos 1458/2026')
  expect(text).toContain('una provisión de fondos de 500,00 €')
  expect(text).not.toContain('{')
})
```

Otro comprueba que una variable sin valor hace fallar el documento en lugar de dejarlo con un hueco:

```ts
it('fallan si falta una variable', async () => {
  const data = templateData('engagement', matter, engagement)
  delete data.feesVat

  await expect(renderDocx('hoja-de-encargo.docx', data)).rejects.toThrow('feesVat')
})
```

El test del PDF necesita Gotenberg. Antes de empezar se comprueba si responde, y si no, el test se salta con `it.skipIf`:

```ts
const gotenberg = await fetch(`${process.env.GOTENBERG_URL ?? 'http://localhost:3402'}/health`, { signal: AbortSignal.timeout(2000) })
  .then((response) => response.ok)
  .catch(() => false)
```

```ts
it.skipIf(!gotenberg)('se guardan en Word y en PDF', async () => {
  const { document, pdfError } = await generateDocument(matterId, 'engagement', engagement)

  expect(pdfError).toBeNull()
  expect((await readFile(path.join(DOCUMENTS_DIR, document.docxPath))).subarray(0, 2).toString()).toBe('PK')
  expect((await readFile(path.join(DOCUMENTS_DIR, document.pdfPath!))).subarray(0, 5).toString()).toBe('%PDF-')
})
```

Añade `GOTENBERG_URL: 'http://localhost:3402'` a las variables de entorno de `vitest.config.mts` y ejecuta los tests:

```bash
npm test
```

El repositorio tiene veinticinco tests, los dieciséis del tutorial anterior y nueve de los documentos, que cubren también los importes, la provisión de fondos vacía, el IBAN y la generación sin Gotenberg.

## Finalizando

Ya tienes un despacho que genera sus hojas de encargo y sus requerimientos de pago desde plantillas de Word, los guarda en Word y en PDF y los deja descargables desde cada expediente. Si quieres llevarlo más lejos, estas son las mejoras que haría a continuación:

- **Plantillas desde la aplicación**: subir y cambiar las plantillas desde una pantalla, en lugar de dejarlas en una carpeta del proyecto. Los Colegios de la Abogacía publican modelos de hojas de encargo (art. 27.2 del Estatuto), que son un buen punto de partida.
- **Firma electrónica**: enviar la hoja de encargo a firmar desde el propio expediente y guardar el PDF firmado.
- **Almacenamiento en la nube**: guardar los documentos en un almacenamiento como R2 o S3 en lugar del disco del servidor, sobre todo si despliegas en un servicio sin disco persistente.
- **Envío fehaciente**: un requerimiento de pago sirve de poco si no se puede probar que llegó. Lo habitual es enviarlo por burofax o por un servicio de correo electrónico certificado.
- **Login**: la ruta de descarga es el lugar en el que comprobar que quien pide un documento trabaja en el despacho.

Si tu despacho necesita automatizar sus documentos con plantillas propias, firma electrónica o generación masiva para cientos de expedientes, en Kenodo nos dedicamos a la [automatización de documentos para despachos de abogados](https://kenodo.com/es/industrias/legal/automatizacion-de-documentos).

Todo el código de este tutorial está en el [repositorio de los contratos con Next.js en GitHub](https://github.com/neoguias/tutorial-contratos-plantillas-nextjs).

Esto ha sido todo. Espero que este tutorial te haya resultado útil.
