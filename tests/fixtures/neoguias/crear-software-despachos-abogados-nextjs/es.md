---
title: "Cómo crear un software para despachos de abogados con Next.js"
slug: crear-software-despachos-abogados-nextjs
description: "Crea con Next.js, Prisma y Server Actions un software para despachos de abogados con expedientes, clientes y plazos procesales calculados según la LEC."
date: 2026-12-01
category: nextjs
tags: [react]
author: neeonez
draft: false
---

En este tutorial vamos a ver cómo crear un **software para despachos de abogados con Next.js**. La aplicación llevará los clientes y los expedientes de un despacho, y cuando le digas que ha llegado una notificación del juzgado calculará el día exacto en que vence el plazo, con los fines de semana, los festivos, agosto y la Navidad descontados tal y como manda la Ley de Enjuiciamiento Civil. Cada mañana, además, mandará un correo a cada abogado con los plazos que se le echan encima.

El despacho del ejemplo es Arcos Abogados, un bufete de Sevilla que nos hemos inventado. Trabajaremos con el App Router de Next.js 16, Prisma sobre SQLite y Server Actions. La pieza central es un pequeño calendario judicial escrito como funciones puras de TypeScript. El servidor lo usa para guardar los plazos, y el navegador usa exactamente las mismas funciones para enseñarte el vencimiento mientras rellenas el formulario, sin una sola petición de por medio.

En [Crowd Legal](https://crowd.legal), la plataforma que he creado para despachos con litigios individuales, masivos y colectivos, el cómputo de plazos también es código determinista, sin IA de por medio, que salta los fines de semana, agosto y los festivos de cada territorio. Un vencimiento mal calculado ya no tiene arreglo, así que es de las partes que prefiero poder explicar línea a línea.

## Introducción

En un despacho, un plazo que se pasa no tiene arreglo. Si el último día para contestar una demanda era el martes y el escrito sale el jueves, el cliente pierde la oportunidad de defenderse, y no hay disculpa que lo compense. Por eso los abogados viven con una agenda de vencimientos, y por eso calcular bien esos vencimientos es lo primero que tiene que hacer bien cualquier programa de gestión de despachos.

La dificultad es que los plazos procesales se cuentan en días hábiles, y qué es un día hábil depende del calendario de cada juzgado. Nuestra aplicación tendrá cinco pantallas:

- **Agenda**: los plazos sin presentar que vencen en los próximos quince días, agrupados por día y con un color según lo que queda.
- **Expedientes**: el listado de asuntos del despacho con su buscador, el abogado que lleva cada uno y su próximo plazo.
- **Ficha del expediente**: los datos del asunto, sus plazos y un formulario para apuntar una notificación nueva.
- **Clientes**: los particulares y las empresas a los que representa el despacho.
- **Festivos**: los días festivos que cuentan para los plazos, con un formulario para añadir los locales.

Para seguir el tutorial te vendrá bien tener algunos conocimientos previos:

- **JavaScript**: la [guía de JavaScript](/javascript/) y, sobre todo, [funciones asíncronas con async/await](/async-await-javascript/), porque cada consulta a la base de datos lo es.
- **React**: el [tutorial de introducción a React](/tutorial-react/) y [cómo crear una aplicación con React usando Hooks](/tutorial-react-hooks/).
- **Node.js**: [cómo instalar Node.js](/instalar-node/) y [Node.js y npm](/node-npm/). Necesitarás Node 22 o una versión posterior.
- **Consola**: el [tutorial de introducción a la línea de comandos](/linea-de-comandos/).

Si es tu primera aplicación con Next.js y Prisma, en el tutorial del [CRM inmobiliario con Next.js](/crear-crm-inmobiliario-nextjs/) tienes la base explicada con más calma.

::: if-published post="crear-software-despachos-abogados-laravel"
Si trabajas con PHP, tienes la misma aplicación hecha con Livewire en [cómo crear un software para despachos de abogados con Laravel](/crear-software-despachos-abogados-laravel/).
:::

El [código completo del proyecto está en GitHub](https://github.com/neoguias/tutorial-software-despachos-nextjs). Cuando terminemos, la agenda del despacho tendrá este aspecto.

![Agenda de un software para despachos de abogados hecho con Next.js, con los plazos agrupados por día de vencimiento](/images/posts/crear-software-despachos-abogados-nextjs/agenda.webp)

## Cómo se cuentan los plazos procesales

Antes de programar nada conviene tener claras las reglas, porque el código no es más que su traducción. Nos centraremos en la jurisdicción civil, que se rige por la [Ley de Enjuiciamiento Civil](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323), y en los plazos señalados en días, que son la gran mayoría. Las reglas que vamos a aplicar son cuatro:

- **Desde cuándo**: el plazo empieza a correr el día siguiente a la notificación y el último día cuenta entero. En los plazos señalados por días no se cuentan los inhábiles ([art. 133](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a133)).
- **Qué días son inhábiles**: los sábados, los domingos, los días que van del 24 de diciembre al 6 de enero, las fiestas nacionales y los festivos de la comunidad autónoma o de la localidad. Todo el mes de agosto es inhábil también ([art. 130.2](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a130)).
- **Lo urgente**: en las actuaciones urgentes agosto es hábil ([art. 131.3](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a131)), y para sus plazos solo se descuentan los sábados, los domingos y los festivos (art. 133.2).
- **El día de gracia**: un escrito sujeto a plazo se puede presentar hasta las 15:00 del día hábil siguiente al vencimiento ([art. 135.5](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a135)).

Con estas reglas, la fecha de vencimiento depende de una lista de festivos. Los nacionales y los autonómicos los publica cada año el BOE en una resolución de la Dirección General de Trabajo, y los locales, el boletín de cada comunidad. Para Sevilla, los de 2026 y 2027 están en las resoluciones [BOE-A-2025-21667](https://www.boe.es/diario_boe/txt.php?id=BOE-A-2025-21667) y [BOE-A-2026-21254](https://www.boe.es/diario_boe/txt.php?id=BOE-A-2026-21254), y los locales de 2026 en el BOJA número 197, de 14 de octubre de 2025. Los locales de 2027 todavía no se han publicado, y eso nos viene bien para ver cómo se añaden desde la aplicación.

## Instalación de Next.js y Prisma

Empezaremos creando el proyecto y añadiéndole lo necesario para guardar los datos, validar los formularios y mandar correos.

### Crea el proyecto

Crea una aplicación de Next.js con la configuración recomendada:

```bash
npx create-next-app@latest despacho --yes
cd despacho
```

La opción `--yes` evita las preguntas del asistente y activa TypeScript, Tailwind CSS, el App Router y Cache Components. Con Cache Components, Next.js intenta preparar cada página por adelantado, de modo que todo lo que dependa de la petición, como una consulta a la base de datos o los parámetros de la dirección, tiene que ir dentro de un `<Suspense>`. Te lo irás encontrando en cada pantalla.

### Instala las dependencias

La aplicación usará estas herramientas:

- **Prisma**: el ORM. Describes las tablas en un esquema y Prisma genera las migraciones y un cliente con tipos para consultarlas.
- **better-sqlite3**: el driver de SQLite para Node, que Prisma 7 usa a través de un adaptador. Con SQLite no tienes que instalar ningún servidor de bases de datos.
- **Zod**: valida lo que llega de los formularios y lo convierte a los tipos correctos.
- **nodemailer**: manda el correo de cada mañana.
- **Vitest**: ejecuta los tests. Vamos a probar el cómputo de plazos con fechas reales, así que lo necesitaremos pronto.
- **tsx** y **dotenv**: ejecutan los scripts de TypeScript desde la consola, como el que carga los datos de ejemplo, con las variables del archivo `.env`.

Instala primero las dependencias de la aplicación y después las de desarrollo:

```bash
npm install @prisma/client @prisma/adapter-better-sqlite3 better-sqlite3 zod nodemailer
npm install --save-dev prisma tsx dotenv vitest @types/node@24 @types/better-sqlite3 @types/nodemailer
```

Fíjate en `@types/node@24`. El asistente de Next.js instala los tipos de Node 20, y Vitest 5 pide los de Node 22 o los de la 24 en adelante, así que sin esa versión npm se niega a resolver las dependencias.

### Configura la conexión

Crea el archivo `.env` en la raíz del proyecto:

```ini
DATABASE_URL="file:./dev.db"
TZ="Europe/Madrid"
APP_URL="http://localhost:3000"
```

`DATABASE_URL` indica dónde está el archivo de SQLite. `TZ` fija la zona horaria de Node, y `APP_URL` es la dirección de la aplicación, que pondremos en los correos. Después crea `prisma.config.ts`, que le dice a Prisma dónde está el esquema, dónde guardar las migraciones y cómo cargar los datos de ejemplo:

```ts
import "dotenv/config";
import { defineConfig } from "prisma/config";

export default defineConfig({
  schema: "prisma/schema.prisma",
  migrations: {
    path: "prisma/migrations",
    seed: "tsx prisma/seed.ts",
  },
  datasource: {
    url: process.env["DATABASE_URL"],
  },
});
```

Por último, añade al `.gitignore` el cliente que genera Prisma y la base de datos, porque los dos salen del código:

```ini
/app/generated/prisma
*.db
*.db-journal
```

## El esquema de la base de datos

El despacho necesita cinco tablas, que son los abogados, los clientes, los expedientes, los plazos y los festivos.

### Define los modelos

Crea el archivo `prisma/schema.prisma` con el generador del cliente y la fuente de datos:

```prisma
generator client {
  provider = "prisma-client"
  output   = "../app/generated/prisma"
}

datasource db {
  provider = "sqlite"
}
```

Los abogados solo necesitan su nombre y su correo, que es donde les llegará el aviso de cada mañana. Los clientes pueden ser particulares o empresas:

```prisma
model Lawyer {
  id      Int      @id @default(autoincrement())
  name    String
  email   String   @unique
  matters Matter[]
}
```

```prisma
model Client {
  id        Int      @id @default(autoincrement())
  name      String
  kind      String
  taxId     String?
  email     String?
  phone     String?
  matters   Matter[]
  createdAt DateTime @default(now())
}
```

Cada expediente pertenece a un cliente y tiene un abogado responsable. El juzgado y el número de autos son opcionales, porque muchos asuntos empiezan antes de llegar a los tribunales:

```prisma
model Matter {
  id         Int        @id @default(autoincrement())
  reference  String     @unique
  title      String
  client     Client     @relation(fields: [clientId], references: [id])
  clientId   Int
  lawyer     Lawyer     @relation(fields: [lawyerId], references: [id])
  lawyerId   Int
  procedure  String
  court      String?
  caseNumber String?
  status     String     @default("open")
  deadlines  Deadline[]
  createdAt  DateTime   @default(now())
}
```

El modelo del plazo guarda la fecha de la notificación, los días hábiles, si es urgente y el vencimiento ya calculado. Las fechas van como texto en lugar de `DateTime`:

```prisma
model Deadline {
  id          Int       @id @default(autoincrement())
  matter      Matter    @relation(fields: [matterId], references: [id], onDelete: Cascade)
  matterId    Int
  action      String
  notifiedOn  String
  days        Int
  urgent      Boolean   @default(false)
  dueOn       String
  completedAt DateTime?
  createdAt   DateTime  @default(now())

  @@index([completedAt, dueOn])
}
```

Un `DateTime` es un instante, como las 23:00 del 3 de diciembre en Madrid, que en UTC ya es el día 4 a las 00:00. Un vencimiento, en cambio, es un día del calendario. Guardarlo como `2026-12-04` evita que una zona horaria lo mueva de día, y además deja comparar fechas como texto, porque el orden alfabético coincide con el cronológico. El índice sobre `completedAt` y `dueOn` es el que usará la agenda para buscar los plazos abiertos por fecha.

Los festivos cierran el esquema:

```prisma
model Holiday {
  id    Int    @id @default(autoincrement())
  date  String @unique
  name  String
  scope String
}
```

### Crea la base de datos

Crea la primera migración y genera el cliente de Prisma:

```bash
npx prisma migrate dev --name init
npx prisma generate
```

Desde Prisma 7, `migrate dev` ya no genera el cliente, así que el segundo comando es necesario. Para usarlo desde Next.js, crea `lib/db.ts`:

```ts
import { PrismaBetterSqlite3 } from '@prisma/adapter-better-sqlite3'
import { PrismaClient } from '@/app/generated/prisma/client'

const globalForPrisma = globalThis as unknown as { db?: PrismaClient }

export const db =
  globalForPrisma.db ??
  new PrismaClient({
    adapter: new PrismaBetterSqlite3({ url: process.env.DATABASE_URL ?? 'file:./dev.db' }),
  })

if (process.env.NODE_ENV !== 'production') {
  globalForPrisma.db = db
}
```

En desarrollo, Next.js recarga los módulos con cada cambio que haces en el código, y cada recarga abriría una conexión nueva. Por eso, fuera de producción, el cliente se guarda en `globalThis` y las recargas siguientes reutilizan el mismo.

## El calendario judicial

Ahora viene la parte que hace útil la aplicación. Antes de escribir las reglas, guardaremos en un archivo los datos del despacho que no van a la base de datos.

### Define los datos del despacho

Crea `lib/firm.ts` con el nombre del despacho, su sede y los plazos más habituales:

```ts
export const FIRM = 'Arcos Abogados'

export const REGION = 'Andalucía'
export const LOCALITY = 'Sevilla'

export const AGENDA_DAYS = 15
export const REMINDER_BUSINESS_DAYS = 3

export const CLIENT_KINDS = { person: 'Particular', company: 'Empresa' } as const

export const PROCEDURES = {
  ordinary: 'Juicio ordinario',
  verbal: 'Juicio verbal',
  payment_order: 'Monitorio',
  enforcement: 'Ejecución',
} as const

export const MATTER_STATUSES = { open: 'Abierto', closed: 'Archivado' } as const

export const HOLIDAY_SCOPES = { national: 'Nacional', regional: REGION, local: LOCALITY } as const

export const PRESETS = [
  { action: 'Contestación a la demanda (juicio ordinario)', days: 20, article: '404.1' },
  { action: 'Contestación a la demanda (juicio verbal)', days: 10, article: '438.1' },
  { action: 'Pago u oposición en el monitorio', days: 20, article: '815.1' },
  { action: 'Recurso de reposición', days: 5, article: '452.1' },
  { action: 'Recurso de apelación', days: 20, article: '458.1' },
  { action: 'Oposición a la ejecución', days: 10, article: '556.1' },
] as const
```

`FIRM` es el nombre del despacho, tan inventado como los clientes y los asuntos de los datos de ejemplo. `REGION` y `LOCALITY` son la comunidad y la ciudad donde está su sede. Importan porque un plazo se cuenta con los festivos de la comunidad y de la localidad del juzgado que recibe el escrito, y este despacho presenta sus escritos en los juzgados de su misma ciudad. `AGENDA_DAYS` fija cuántos días naturales abarca la agenda, y `REMINDER_BUSINESS_DAYS`, con cuántos días hábiles de antelación avisa el correo de las mañanas.

En los objetos, la clave es el valor que se guarda en la base de datos y va en inglés, como el código, y el texto que se enseña va en español.

Cada plazo habitual lleva el artículo de la LEC que lo fija. Son veinte días para contestar en el juicio ordinario ([art. 404.1](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a404)), diez en el verbal, veinte para pagar u oponerse en el monitorio, cinco para el recurso de reposición, veinte para el de apelación ([art. 458.1](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a458)) y diez para oponerse a la ejecución. Así el abogado elige el trámite de una lista y no tiene que acordarse de los días.

En el mismo archivo van las funciones de fechas. Las dos primeras dan el día y la hora de Madrid, esté donde esté el servidor, y el resto, que tienes en el repositorio, escriben fechas como «martes 12 de enero» con `Intl.DateTimeFormat`:

```ts
const TIME_ZONE = 'Europe/Madrid'

export function today(now = new Date()): string {
  return new Intl.DateTimeFormat('en-CA', { timeZone: TIME_ZONE }).format(now)
}

export function timeNow(now = new Date()): string {
  return new Intl.DateTimeFormat('es-ES', { hour: '2-digit', minute: '2-digit', hourCycle: 'h23', timeZone: TIME_ZONE }).format(now)
}
```

`today()` devuelve el día con el mismo formato de texto que tienen las fechas guardadas, como `2026-11-28`, y `timeNow()` devuelve la hora y los minutos con dos cifras, como `14:59`. La hora sirve para saber si todavía no han dado las 15:00 del día de gracia.

### Cuenta los días

Crea el archivo `lib/calendar.ts`. Los festivos van en el tipo `Holidays`, un objeto que tiene cada fecha como clave y el nombre del festivo como valor. Como las fechas son texto, lo primero es una función que sume días a una de ellas. Construir la fecha con `Date.UTC` hace que JavaScript se encargue de los cambios de mes y de año, de modo que `addDays('2026-12-31', 1)` devuelve `'2027-01-01'`:

```ts
export type Holidays = Record<string, string>

export function addDays(date: string, days: number): string {
  const [year, month, day] = date.split('-').map(Number)

  return new Date(Date.UTC(year, month - 1, day + days)).toISOString().slice(0, 10)
}
```

La función más importante dice si un día es hábil y, si no lo es, por qué. Devuelve el motivo como texto, o `null` si el día cuenta, y con `urgent` activado deja de tratar como inhábiles agosto y la Navidad, como mandan los artículos 131.3 y 133.2. El motivo nos servirá luego para enseñarle al abogado qué días se ha saltado el cómputo:

```ts
export function closedReason(date: string, holidays: Holidays, urgent = false): string | null {
  const weekday = new Date(`${date}T00:00:00Z`).getUTCDay()
  const [, month, day] = date.split('-').map(Number)

  if (weekday === 6) return 'Sábado'
  if (weekday === 0) return 'Domingo'

  if (!urgent && month === 8) return 'Agosto'
  if (!urgent && ((month === 12 && day >= 24) || (month === 1 && day <= 6))) return 'Del 24 de diciembre al 6 de enero'

  return holidays[date] ?? null
}
```

El orden de las comprobaciones importa. Fuera de lo urgente, agosto y la Navidad son inhábiles de principio a fin, así que un festivo que caiga dentro no añade nada. Si el 25 de diciembre devolviera el nombre del festivo, el formulario enseñaría «Natividad del Señor» y, aparte, el periodo de Navidad, cuando el día ya era inhábil por estar dentro de ese periodo. En lo urgente sí se comprueban los festivos, porque son lo único que se descuenta además de los fines de semana.

Con esa función, el vencimiento sale de ir avanzando día a día desde la notificación y contar solo los hábiles:

```ts
export function isBusinessDay(date: string, holidays: Holidays, urgent = false): boolean {
  return closedReason(date, holidays, urgent) === null
}

export function dueDate(notifiedOn: string, days: number, holidays: Holidays, urgent = false): string {
  let date = notifiedOn
  let counted = 0

  while (counted < days) {
    date = addDays(date, 1)
    if (isBusinessDay(date, holidays, urgent)) counted++
  }

  return date
}
```

Al empezar en el día siguiente a la notificación y saltarse los inhábiles, el último día contado siempre es hábil. Por eso no hace falta aplicar aparte la regla del art. 133.4, que prorroga al día hábil siguiente los plazos que terminan en un inhábil.

### Calcula el día de gracia

El escrito se puede presentar hasta las 15:00 del día hábil siguiente al vencimiento, así que nos basta con buscar ese día:

```ts
export function nextBusinessDay(date: string, holidays: Holidays, urgent = false): string {
  let next = addDays(date, 1)

  while (!isBusinessDay(next, holidays, urgent)) {
    next = addDays(next, 1)
  }

  return next
}
```

```ts
export const FILING_TIME = '15:00'

export function filingDay(dueOn: string, holidays: Holidays, urgent = false): string {
  return nextBusinessDay(dueOn, holidays, urgent)
}
```

Si un plazo vence el viernes 4 de diciembre de 2026, el lunes 7 y el martes 8 son festivos y el día de gracia es el miércoles 9. Si vence el 31 de julio, el día de gracia es el 1 de septiembre, porque agosto entero es inhábil.

### Calcula el estado de cada plazo

La agenda pinta cada plazo de un color según cómo esté. Para eso necesitamos contar los días hábiles que quedan, desde mañana hasta el día del vencimiento, los dos incluidos, y una lista de los días inhábiles de un periodo con el motivo de cada uno, que usará el formulario:

```ts
export function businessDaysUntil(from: string, dueOn: string, holidays: Holidays, urgent = false): number {
  let count = 0

  for (let date = addDays(from, 1); date <= dueOn; date = addDays(date, 1)) {
    if (isBusinessDay(date, holidays, urgent)) count++
  }

  return count
}
```

```ts
export function closedDaysBetween(from: string, to: string, holidays: Holidays, urgent = false): Holidays {
  const closed: Holidays = {}

  for (let date = from; date <= to; date = addDays(date, 1)) {
    const reason = closedReason(date, holidays, urgent)
    if (reason) closed[date] = reason
  }

  return closed
}
```

Los estados posibles van en un objeto con su texto y en otro con las clases de Tailwind de su etiqueta:

```ts
export const DEADLINE_STATES = {
  done: 'Presentado',
  missed: 'Vencido',
  grace_day: 'Día de gracia',
  due_today: 'Vence hoy',
  soon: 'Vence pronto',
  pending: 'En plazo',
} as const

export type DeadlineState = keyof typeof DEADLINE_STATES

export const STATE_BADGES: Record<DeadlineState, string> = {
  done: 'bg-emerald-50 text-emerald-700',
  missed: 'bg-red-100 text-red-800',
  grace_day: 'bg-red-100 text-red-800',
  due_today: 'bg-red-100 text-red-800',
  soon: 'bg-amber-100 text-amber-800',
  pending: 'bg-slate-100 text-slate-600',
}
```

La función que decide el estado recibe el día y la hora actuales como parámetro, con la hora del despacho por defecto. Así los tests pueden fijar el momento exacto:

```ts
type DeadlineDates = { dueOn: string; urgent: boolean; completedAt: Date | null }

export function deadlineState(
  deadline: DeadlineDates,
  holidays: Holidays,
  now: { day: string; time: string } = { day: today(), time: timeNow() },
): DeadlineState {
  if (deadline.completedAt) return 'done'
  if (now.day === deadline.dueOn) return 'due_today'

  if (now.day > deadline.dueOn) {
    const filing = filingDay(deadline.dueOn, holidays, deadline.urgent)
    const inTime = now.day < filing || (now.day === filing && now.time < FILING_TIME)

    return inTime ? 'grace_day' : 'missed'
  }

  return businessDaysUntil(now.day, deadline.dueOn, holidays, deadline.urgent) <= REMINDER_BUSINESS_DAYS ? 'soon' : 'pending'
}
```

Un plazo vencido no está perdido hasta las 15:00 de su día de gracia. El día de gracia es como la última vida de una máquina recreativa. No conviene gastarla a propósito, pero tranquiliza saber que está ahí. Si vence el viernes, el sábado sigue estando en el día de gracia, porque aún se puede presentar el lunes.

### Prueba el cómputo con fechas reales

Con unas reglas tan delicadas, los tests no son opcionales. Crea `vitest.config.mts` en la raíz del proyecto:

```ts
import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vitest/config'

export default defineConfig({
  resolve: {
    alias: { '@': fileURLToPath(new URL('.', import.meta.url)) },
  },
  test: {
    env: { DATABASE_URL: 'file:./test.db', TZ: 'Europe/Madrid' },
    globalSetup: './tests/global-setup.ts',
    fileParallelism: false,
  },
})
```

Los tests que tocan la base de datos usan una propia, `test.db`, que `tests/global-setup.ts` crea de cero antes de ejecutarlos:

```ts
import { execSync } from 'node:child_process'
import { rmSync } from 'node:fs'

export default function setup() {
  rmSync('test.db', { force: true })
  execSync('npx prisma migrate deploy', { env: { ...process.env, DATABASE_URL: 'file:./test.db' }, stdio: 'ignore' })
}
```

Ahora crea `tests/calendar.test.ts` con los festivos de Sevilla que caen cerca de las fechas de los ejemplos:

```ts
import { describe, expect, it } from 'vitest'
import { closedReason, deadlineState, dueDate, filingDay } from '@/lib/calendar'

const holidays = {
  '2026-08-15': 'Asunción de la Virgen',
  '2026-12-07': 'Lunes siguiente al Día de la Constitución Española',
  '2026-12-08': 'Inmaculada Concepción',
  '2026-12-25': 'Natividad del Señor',
  '2027-01-01': 'Año Nuevo',
  '2027-01-06': 'Epifanía del Señor',
}
```

Cada caso es un día real de 2026. Uno comprueba que el puente de diciembre alarga el plazo, y otro que la Navidad lo lleva hasta enero:

```ts
it('se salta los festivos', () => {
  expect(dueDate('2026-12-03', 5, holidays)).toBe('2026-12-14')
  expect(dueDate('2026-12-03', 5, {})).toBe('2026-12-10')
})
```

```ts
it('se salta del 24 de diciembre al 6 de enero', () => {
  expect(dueDate('2026-12-18', 5, holidays)).toBe('2027-01-08')
})
```

Lo urgente tiene su propio caso, en el que agosto y la Navidad sí cuentan pero el 25 de diciembre no:

```ts
it('cuenta agosto y la Navidad en lo urgente, pero no los festivos', () => {
  expect(dueDate('2026-07-29', 5, holidays, true)).toBe('2026-08-05')
  expect(dueDate('2026-12-23', 3, holidays, true)).toBe('2026-12-29')
})
```

Y el último recorre la vida entera de un plazo, de en plazo a vencido pasando por el día de gracia:

```ts
it('va de en plazo a vencido pasando por el día de gracia', () => {
  expect(deadlineState(deadline, holidays, { day: '2026-11-27', time: '10:00' })).toBe('pending')
  expect(deadlineState(deadline, holidays, { day: '2026-12-01', time: '10:00' })).toBe('soon')
  expect(deadlineState(deadline, holidays, { day: '2026-12-04', time: '18:00' })).toBe('due_today')
  expect(deadlineState(deadline, holidays, { day: '2026-12-05', time: '11:00' })).toBe('grace_day')
  expect(deadlineState(deadline, holidays, { day: '2026-12-09', time: '14:59' })).toBe('grace_day')
  expect(deadlineState(deadline, holidays, { day: '2026-12-09', time: '15:00' })).toBe('missed')
})
```

El plazo de este test vence el viernes 4 de diciembre. Después vienen el fin de semana y dos festivos, el lunes 7 y el martes 8, de modo que el escrito todavía entra si se presenta el miércoles 9 antes de las 15:00. A las 14:59 de ese miércoles sigue en el día de gracia, y a las 15:00 ya está vencido.

Añade el script `"test": "vitest run"` a tu `package.json` y ejecútalos:

```bash
npm test
```

En el repositorio hay dieciséis tests, diez del cómputo y seis de la base de datos y la validación. Si Vitest falla nada más arrancar con un error sobre `rolldown-binding`, a npm se le han quedado fuera del `package-lock.json` los binarios de Rolldown, el empaquetador que usa por debajo. Me pasó al instalar las dependencias en dos tandas, y se arregla borrando `node_modules` y `package-lock.json` y volviendo a ejecutar `npm install`.

## Los festivos y los datos de ejemplo

El calendario trabaja con un objeto de festivos, y esos festivos viven en la base de datos. Crea `lib/deadlines.ts`, donde irá todo lo que une las dos cosas, y empieza por la función que los carga y los devuelve con la forma que esperan las funciones del calendario:

```ts
export async function loadHolidays(): Promise<Holidays> {
  const holidays = await db.holiday.findMany({ orderBy: { date: 'asc' } })

  return Object.fromEntries(holidays.map((holiday) => [holiday.date, holiday.name]))
}
```

### Carga los datos de ejemplo

Crea `prisma/seed.ts` con los festivos de Sevilla de 2026 y 2027. Los nacionales y el Día de Andalucía salen de la columna de Andalucía de las dos resoluciones de la Dirección General de Trabajo citadas al principio, y los locales de 2026, del BOJA número 197. Los locales de 2027 todavía no se han publicado, así que se añadirán desde la pantalla de festivos:

```ts
const HOLIDAYS = {
  national: {
    '2026-01-01': 'Año Nuevo',
    '2026-01-06': 'Epifanía del Señor',
    '2026-04-02': 'Jueves Santo',
    '2026-04-03': 'Viernes Santo',
    '2026-05-01': 'Fiesta del Trabajo',
    '2026-08-15': 'Asunción de la Virgen',
    '2026-10-12': 'Fiesta Nacional de España',
    '2026-11-02': 'Día siguiente a Todos los Santos',
    '2026-12-07': 'Lunes siguiente al Día de la Constitución Española',
    '2026-12-08': 'Inmaculada Concepción',
    '2026-12-25': 'Natividad del Señor',
    '2027-01-01': 'Año Nuevo',
    '2027-01-06': 'Epifanía del Señor',
    '2027-03-25': 'Jueves Santo',
    '2027-03-26': 'Viernes Santo',
    '2027-05-01': 'Fiesta del Trabajo',
    '2027-08-16': 'Lunes siguiente a la Asunción de la Virgen',
    '2027-10-12': 'Fiesta Nacional de España',
    '2027-11-01': 'Todos los Santos',
    '2027-12-06': 'Día de la Constitución Española',
    '2027-12-08': 'Inmaculada Concepción',
    '2027-12-25': 'Natividad del Señor',
  },
  regional: {
    '2026-02-28': 'Día de Andalucía',
    '2027-03-01': 'Día de Andalucía',
  },
  local: {
    '2026-04-22': 'Miércoles de Feria',
    '2026-06-04': 'Corpus Christi',
  },
}
```

Son veintiséis entre 2026 y 2027. Debajo van los expedientes, cada uno con sus plazos. De cada plazo se indica el trámite, hace cuántos días se notificó y sus días hábiles:

```ts
const MATTERS = [
  { client: 'giralda', lawyer: 'lucia', reference: '2026/031', title: 'Reclamación de cantidad a Construcciones Itálica', procedure: 'ordinary', court: 'Juzgado de Primera Instancia n.º 11 de Sevilla', caseNumber: '1458/2026', deadlines: [['Recurso de reposición contra la diligencia de ordenación', 2, 5]] },
  { client: 'community', lawyer: 'javier', reference: '2026/034', title: 'Monitorio por cuotas impagadas del 2.º B', procedure: 'payment_order', court: 'Juzgado de Primera Instancia n.º 2 de Sevilla', caseNumber: '2210/2026', deadlines: [['Alegaciones requeridas por diligencia de ordenación', 6, 5]] },
  { client: 'antonio', lawyer: 'marta', reference: '2026/036', title: 'Daños en vehículo por la colisión en la SE-30', procedure: 'verbal', court: 'Juzgado de Primera Instancia n.º 7 de Sevilla', caseNumber: '1877/2026', deadlines: [['Contestación a la demanda (juicio verbal)', 8, 10]] },
  { client: 'rocio', lawyer: 'lucia', reference: '2026/038', title: 'Vicios ocultos en la compraventa de una vivienda en Triana', procedure: 'ordinary', court: 'Juzgado de Primera Instancia n.º 4 de Sevilla', caseNumber: '1590/2026', deadlines: [['Recurso de apelación', 12, 20]] },
  { client: 'aljarafe', lawyer: 'javier', reference: '2026/040', title: 'Ejecución de sentencia contra Distribuciones Bética', procedure: 'enforcement', court: 'Juzgado de Primera Instancia n.º 11 de Sevilla', caseNumber: '640/2026', deadlines: [['Alegaciones a la oposición a la ejecución', 4, 5]] },
  { client: 'carmen', lawyer: 'marta', reference: '2026/041', title: 'Oposición a un monitorio de una entidad financiera', procedure: 'payment_order', court: 'Juzgado de Primera Instancia n.º 2 de Sevilla', caseNumber: '2350/2026', deadlines: [['Pago u oposición en el monitorio', 1, 20]] },
  { client: 'giralda', lawyer: 'lucia', reference: '2026/043', title: 'Reclamación a la aseguradora por el incendio del taller', procedure: 'ordinary', court: null, caseNumber: null, deadlines: [] },
  { client: 'aljarafe', lawyer: 'javier', reference: '2026/044', title: 'Demanda de un distribuidor por resolución del contrato', procedure: 'ordinary', court: 'Juzgado de Primera Instancia n.º 9 de Sevilla', caseNumber: '2412/2026', deadlines: [['Contestación a la demanda (juicio ordinario)', 20, 20]] },
] as const
```

Las notificaciones se fechan contando hacia atrás desde hoy, de modo que la agenda siempre tiene algo que enseñar, y el vencimiento se calcula con el mismo `dueDate` que usará la aplicación:

```ts
const holidays = await loadHolidays()

for (const { client, lawyer, deadlines, ...matter } of MATTERS) {
  await db.matter.create({
    data: {
      ...matter,
      clientId: clients[client].id,
      lawyerId: lawyers[lawyer].id,
      deadlines: {
        create: deadlines.map(([action, daysAgo, days]) => {
          const notifiedOn = addDays(today(), -daysAgo)

          return { action, notifiedOn, days, dueOn: dueDate(notifiedOn, days, holidays) }
        }),
      },
    },
  })
}
```

Carga los datos:

```bash
npx prisma db seed
```

## Formularios con Zod y Server Actions

Los formularios se validan con Zod en el servidor y se guardan con Server Actions, sin ninguna ruta de API.

### Valida los datos

Crea `lib/validation.ts`. El esquema más interesante es el de los plazos:

```ts
export const deadlineSchema = z.object({
  action: z.string().trim().min(1, 'Rellena el trámite.').max(160, 'El trámite no puede tener más de 160 caracteres.'),
  notifiedOn: day('Rellena la fecha de la notificación.').refine((date) => date <= today(), 'La notificación no puede ser de un día que aún no ha llegado.'),
  days: whole('Rellena los días.').min(1, 'El plazo tiene que ser de un día como mínimo.').max(365, 'El plazo no puede pasar de 365 días.'),
  urgent: z.preprocess((value) => value === 'on', z.boolean()),
})
```

`z.iso.date()` acepta justo lo que manda un `<input type="date">`, una fecha como `2026-11-27`. La notificación no puede ser de un día futuro, y como las fechas son texto basta con compararlas con la de hoy. La casilla de urgente tiene truco. Un checkbox sin marcar no se envía con el formulario, así que la convertimos en un booleano mirando si ha llegado o no.

En el repositorio están también los esquemas de los expedientes, los clientes y los festivos, más la función `fieldErrors` que deja los errores de Zod listos para pintarlos debajo de cada campo.

### Crea las Server Actions

Crea `app/actions.ts`. La acción que guarda un plazo vuelve a calcular el vencimiento en el servidor:

```ts
export async function addDeadline(matterId: number, _state: FormState, formData: FormData): Promise<FormState> {
  const values = Object.fromEntries(formData) as Record<string, string>
  const parsed = deadlineSchema.safeParse(values)
  if (!parsed.success) {
    return { errors: fieldErrors(parsed.error), values }
  }

  const { notifiedOn, days, urgent } = parsed.data
  const dueOn = dueDate(notifiedOn, days, await loadHolidays(), urgent)

  await db.deadline.create({ data: { matterId, ...parsed.data, dueOn } })

  refresh()

  return { errors: {}, message: `Plazo guardado. Vence el ${dayLabel(dueOn)}.` }
}
```

El navegador ya habrá enseñado la fecha, pero lo que se guarda es lo que calcula el servidor con los festivos que hay en ese momento en la base de datos. El mensaje de vuelta se enseña en el formulario cuando todo ha ido bien.

## Las pantallas del despacho

Con las reglas y los datos listos, construiremos las pantallas, empezando por el layout que las envuelve.

### Crea el layout

Sustituye `app/layout.tsx` por un layout con el menú del despacho:

```tsx
export const metadata: Metadata = {
  title: { template: `%s · ${FIRM}`, default: FIRM },
}

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="es">
      <body className="min-h-screen bg-slate-50 text-slate-800 antialiased">
        <header className="border-b border-slate-200 bg-white">
          <Suspense fallback={<NavLinks />}>
            <Nav />
          </Suspense>
        </header>
        <main className="mx-auto max-w-6xl px-4 py-8">{children}</main>
      </body>
    </html>
  )
}
```

El menú es un componente de cliente porque marca la sección actual con `usePathname()`. La ruta solo se conoce al recibir la petición, así que el menú va dentro de un `<Suspense>`. Crea `components/nav.tsx`:

```tsx
export function Nav() {
  return <NavLinks pathname={usePathname()} />
}
```

```tsx
export function NavLinks({ pathname }: { pathname?: string }) {
  const isCurrent = (href: string) => (href === '/' ? pathname === '/' : pathname?.startsWith(href))

  return (
    <nav className="mx-auto flex max-w-6xl items-center gap-6 px-4 py-3">
      <span className="font-semibold text-indigo-700">{FIRM}</span>
      {links.map((link) => (
        <Link
          key={link.href}
          href={link.href}
          className={`text-sm hover:text-indigo-700 ${isCurrent(link.href) ? 'font-semibold text-indigo-700' : ''}`}
        >
          {link.label}
        </Link>
      ))}
    </nav>
  )
}
```

La agenda es la portada y su dirección es `/`, por la que empiezan todas las rutas, así que su enlace solo se marca cuando la ruta es justo esa. Los demás se marcan con `startsWith()`.

Los filtros de la agenda y de los expedientes guardan su valor en la dirección, para que un enlace comparta también el filtro. Crea `components/url-select.tsx`:

```tsx
export function UrlSelect({ name, options, placeholder, fallback = '' }: Props) {
  const router = useRouter()
  const pathname = usePathname()
  const searchParams = useSearchParams()

  function update(value: string) {
    const params = new URLSearchParams(searchParams)
    if (value === fallback) params.delete(name)
    else params.set(name, value)
    router.replace(`${pathname}?${params}`)
  }

  return (
    <select
      defaultValue={searchParams.get(name) ?? fallback}
      onChange={(e) => update(e.target.value)}
      className="rounded border border-slate-300 px-2 py-1.5 text-sm"
    >
      {placeholder !== undefined && <option value="">{placeholder}</option>}
      {Object.entries(options).map(([value, text]) => (
        <option key={value} value={value}>{text}</option>
      ))}
    </select>
  )
}
```

La propiedad `fallback` es el valor que enseña el desplegable cuando la dirección no trae ninguno, y si lo vuelves a elegir, el parámetro desaparece de la dirección.

### Crea la agenda

La agenda es la página de inicio. Crea `app/page.tsx` con la cabecera y el filtro por abogado:

```tsx
export default function AgendaPage({ searchParams }: { searchParams: SearchParams }) {
  return (
    <div>
      <div className="mb-6 flex flex-wrap items-center gap-3">
        <h1 className="mr-auto text-2xl font-semibold">Agenda</h1>
        <Suspense>
          <LawyerFilter />
        </Suspense>
      </div>

      <Suspense fallback={<p className="text-slate-500">Cargando plazos…</p>}>
        <Agenda searchParams={searchParams} />
      </Suspense>
    </div>
  )
}
```

```tsx
async function LawyerFilter() {
  await connection()

  const lawyers = await db.lawyer.findMany({ orderBy: { name: 'asc' } })

  return <UrlSelect name="abogado" placeholder="Todo el despacho" options={Object.fromEntries(lawyers.map((lawyer) => [lawyer.id, lawyer.name]))} />
}
```

El desplegable no lee nada de la petición, y como SQLite responde al instante, Next.js lo daría por estático y lo prepararía con los abogados que hubiera al compilar. La llamada a `connection()` le avisa de que tiene que leerlo en cada petición.

El listado busca los plazos sin presentar que vencen en los próximos quince días. Los ya vencidos también entran, porque su vencimiento es anterior a hoy, y salen los primeros. Fíjate en que también empieza con `connection()`, aunque ya lee los parámetros de la dirección:

```tsx
async function Agenda({ searchParams }: { searchParams: SearchParams }) {
  await connection()

  const { abogado } = await searchParams
  const until = addDays(today(), AGENDA_DAYS)

  const [holidays, deadlines] = await Promise.all([
    loadHolidays(),
    db.deadline.findMany({
      where: { completedAt: null, dueOn: { lte: until }, ...(abogado ? { matter: { lawyerId: Number(abogado) } } : {}) },
      include: { matter: { include: { client: true, lawyer: true } } },
      orderBy: { dueOn: 'asc' },
    }),
  ])

  const days = Map.groupBy(deadlines, (deadline) => deadline.dueOn)
```

Sin esa llamada, la agenda funcionaba, pero el servidor escribía en su registro que Next.js había encontrado `new Date()` mientras preparaba la página. Next.js prepara de antemano las páginas a las que apuntan los enlaces que hay en pantalla, y el estado de cada plazo depende de la hora. Con `connection()` la agenda queda fuera de esa preparación y se calcula siempre en el momento de la petición. Lo mismo vale para el listado de expedientes, el de clientes y el de festivos.

`Map.groupBy` agrupa los plazos por su día de vencimiento, y cada grupo se pinta como una lista. Para cada plazo se calcula su estado y, si está en el día de gracia, se avisa de hasta cuándo se puede presentar:

```tsx
{list.map((deadline) => {
  const state = deadlineState(deadline, holidays)

  return (
    <li key={deadline.id} className="flex flex-wrap items-center gap-3 px-4 py-3 text-sm">
      <StateBadge state={state} className="w-36" />
      <div className="mr-auto min-w-0">
        <div className="font-medium">
          {deadline.action}
          {deadline.urgent && <span className="text-xs font-normal text-red-700"> · urgente</span>}
        </div>
        <div className="text-xs text-slate-500">
          <Link href={`/expedientes/${deadline.matterId}`} className="text-indigo-700 hover:underline">{deadline.matter.reference}</Link>
          {' · '}{deadline.matter.client.name} · {deadline.matter.lawyer.name}
        </div>
        {state === 'grace_day' && (
          <div className="text-xs text-red-700">
            Aún se puede presentar hasta el {dayLabel(filingDay(deadline.dueOn, holidays, deadline.urgent))} a las {FILING_TIME} (art. 135.5 LEC).
          </div>
        )}
      </div>
      <form action={completeDeadline.bind(null, deadline.id)}>
        <button className="rounded border border-slate-300 px-2 py-1 text-xs hover:bg-slate-50">Presentado</button>
      </form>
    </li>
  )
})}
```

El botón de presentado usa una Server Action con el identificador del plazo atado con `bind`, así que funciona incluso sin JavaScript en el navegador.

### Crea el listado de expedientes

El listado de expedientes tiene un buscador que debe encontrar a «Rocío Márquez» aunque escribas «rocio». SQLite no sabe comparar sin tildes, y para un despacho con unos cientos de expedientes lo más sencillo es filtrar en el propio servidor de Next.js. Añade a `lib/firm.ts` estas dos funciones:

```ts
export function normalize(text: string): string {
  return text.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase()
}
```

```ts
export function matchesSearch(query: string | undefined, ...texts: (string | null)[]): boolean {
  if (!query?.trim()) return true

  return texts.some((text) => text && normalize(text).includes(normalize(query.trim())))
}
```

`matchesSearch()` dice si alguno de los textos que recibe contiene la búsqueda, y cuando la búsqueda está vacía, todo coincide.

En `app/expedientes/page.tsx`, la consulta trae cada expediente con su cliente, su abogado y solo su próximo plazo sin presentar:

```tsx
async function MatterList({ searchParams }: { searchParams: SearchParams }) {
  await connection()

  const { q, abogado, estado = 'open' } = await searchParams

  const [holidays, matters] = await Promise.all([
    loadHolidays(),
    db.matter.findMany({
      where: {
        ...(abogado ? { lawyerId: Number(abogado) } : {}),
        ...(estado !== 'all' ? { status: estado } : {}),
      },
      include: {
        client: true,
        lawyer: true,
        deadlines: { where: { completedAt: null }, orderBy: { dueOn: 'asc' }, take: 1 },
      },
      orderBy: { reference: 'desc' },
    }),
  ])

  const found = matters.filter((matter) => matchesSearch(q, matter.reference, matter.title, matter.caseNumber, matter.client.name))
```

El listado queda con el próximo plazo de cada expediente y su estado en la última columna.

![Listado de expedientes de un despacho de abogados hecho con Next.js, con el próximo plazo de cada uno](/images/posts/crear-software-despachos-abogados-nextjs/expedientes.webp)

Los expedientes nuevos se numeran por años, como 2026/045. En `lib/deadlines.ts`, la función que propone el número siguiente busca el último del año:

```ts
export async function nextReference(year = Number(today().slice(0, 4))): Promise<string> {
  const last = await db.matter.findFirst({ where: { reference: { startsWith: `${year}/` } }, orderBy: { reference: 'desc' } })
  const sequence = last ? Number(last.reference.split('/')[1]) + 1 : 1

  return `${year}/${String(sequence).padStart(3, '0')}`
}
```

Si el último del año es el 2026/045, propone el 2026/046, y si el año aún no tiene ninguno, empieza por el 001.

El formulario de alta es un componente de cliente que se abre y se cierra con un botón. Uno de sus detalles costó encontrarlo. Cuando la acción devuelve errores, React reinicia el formulario y los campos vuelven a su `defaultValue`, pero en un `<select>` no lo vuelve a aplicar y el abogado elegido desaparecía. Con una `key` que cambia con el valor, el desplegable se monta de nuevo con lo que se había elegido:

```tsx
<label className="text-sm sm:col-span-2">Cliente
  <select key={values.clientId} name="clientId" defaultValue={values.clientId ?? ''} className={input}>
    <option value="">Elige uno</option>
    {clients.map((client) => <option key={client.id} value={client.id}>{client.name}</option>)}
  </select>
  <FieldError messages={state.errors.clientId} />
</label>
```

En la captura falta el cliente, y el resto de los datos siguen en su sitio.

![Alta de un expediente en Next.js con el error de validación del cliente y los demás campos conservados](/images/posts/crear-software-despachos-abogados-nextjs/alta.webp)

### Crea la ficha del expediente

La ficha del expediente, en `app/expedientes/[id]/page.tsx`, carga el expediente y los festivos y le pasa los festivos al formulario de plazos:

```tsx
async function MatterDetails({ params }: { params: Params }) {
  await connection()

  const [matter, holidays] = await Promise.all([
    db.matter.findUnique({
      where: { id: Number((await params).id) },
      include: { client: true, lawyer: true, deadlines: { orderBy: { dueOn: 'asc' } } },
    }),
    loadHolidays(),
  ])

  if (!matter) notFound()
```

```tsx
<NewDeadlineForm matterId={matter.id} holidays={holidays} today={today()} />
```

### Calcula el vencimiento en el navegador

El formulario de plazos, en `app/expedientes/[id]/new-deadline-form.tsx`, es donde se nota que el calendario sean funciones puras. Como no tocan la base de datos, el componente de cliente las importa y calcula el vencimiento con cada tecla, con los festivos que le ha pasado la página:

```tsx
const days = Number(fields.days)
const dueOn = fields.notifiedOn && days >= 1 ? dueDate(fields.notifiedOn, days, holidays, fields.urgent) : null

const skipped = dueOn
  ? [...new Set(Object.values(closedDaysBetween(addDays(fields.notifiedOn, 1), dueOn, holidays, fields.urgent)))]
    .filter((reason) => reason !== 'Sábado' && reason !== 'Domingo')
  : []
```

`skipped` reúne los motivos de los días que no han contado entre la notificación y el vencimiento, cada uno una sola vez y sin los sábados ni los domingos.

Al elegir un plazo habitual se rellenan el trámite y los días:

```tsx
function applyPreset(index: string) {
  const preset = index === '' ? null : PRESETS[Number(index)]
  setFields(preset ? { ...fields, preset: index, action: preset.action, days: String(preset.days) } : { ...fields, preset: '' })
}
```

El desplegable de los plazos habituales va fuera del `<form>`. Al principio estaba dentro y, cada vez que el servidor devolvía un error, se quedaba en «Otro» aunque el trámite y los días siguieran siendo los del plazo elegido. React reinicia el formulario al terminar la acción, y con los `<input>` controlados vuelve a poner su valor, pero con el `<select>` no lo hace. Como este desplegable solo sirve para rellenar los otros campos, no necesita enviarse, y fuera del formulario el reinicio no le afecta:

```tsx
<label className="block text-sm">Plazo habitual
  <select value={fields.preset} onChange={(e) => applyPreset(e.target.value)} className={input}>
    <option value="">Otro</option>
    {PRESETS.map((preset, index) => (
      <option key={preset.action} value={index}>{preset.action} ({preset.days} días, art. {preset.article})</option>
    ))}
  </select>
</label>
```

Cuando la acción responde con su mensaje de confirmación, el formulario vuelve a quedar en blanco. Si responde con errores, los campos siguen como estaban:

```tsx
const [answered, setAnswered] = useState(state)
if (state !== answered) {
  setAnswered(state)
  if (state.message) setFields(empty)
}
```

Y debajo de los campos va la vista previa, con los días que no ha contado:

```tsx
{dueOn && (
  <div className="mt-4 rounded bg-indigo-50 p-3 text-sm text-indigo-900">
    <p>Vence el <strong>{dayLabel(dueOn)} de {dueOn.slice(0, 4)}</strong>.</p>
    <p className="text-xs">Se puede presentar hasta el {dayLabel(filingDay(dueOn, holidays, fields.urgent))} a las {FILING_TIME}.</p>
    {skipped.length > 0 && (
      <>
        <p className="mt-2 text-xs">Además de los fines de semana, no cuentan:</p>
        <ul className="mt-1 flex flex-wrap gap-1">
          {skipped.map((reason) => <li key={reason} className="rounded bg-white px-1.5 py-0.5 text-xs">{reason}</li>)}
        </ul>
      </>
    )}
  </div>
)}
```

Si eliges el recurso de apelación con una notificación del 27 de noviembre de 2026, el formulario te dice que vence el martes 12 de enero de 2027 sin haber guardado nada.

![Ficha de un expediente con el vencimiento de un recurso de apelación calculado en el navegador](/images/posts/crear-software-despachos-abogados-nextjs/ficha-plazo.webp)

### Crea la pantalla de festivos

Los festivos locales se publican cada año, y al añadir uno los plazos abiertos que pasan por ese día se alargan. En `lib/deadlines.ts`, la función que los recalcula con los festivos de ese momento devuelve cuántos han cambiado de fecha:

```ts
export async function recalculateOpenDeadlines(): Promise<number> {
  const holidays = await loadHolidays()
  const deadlines = await db.deadline.findMany({ where: { completedAt: null } })
  let moved = 0

  for (const deadline of deadlines) {
    const dueOn = dueDate(deadline.notifiedOn, deadline.days, holidays, deadline.urgent)

    if (dueOn !== deadline.dueOn) {
      await db.deadline.update({ where: { id: deadline.id }, data: { dueOn } })
      moved++
    }
  }

  return moved
}
```

La acción que guarda un festivo la llama justo después de crearlo:

```ts
export async function addHoliday(_state: FormState, formData: FormData): Promise<FormState> {
  const values = Object.fromEntries(formData) as Record<string, string>
  const parsed = holidaySchema.safeParse(values)
  if (!parsed.success) {
    return { errors: fieldErrors(parsed.error), values }
  }

  if (await db.holiday.findUnique({ where: { date: parsed.data.date } })) {
    return { errors: { date: ['Ese día ya está guardado como festivo.'] }, values }
  }

  await db.holiday.create({ data: parsed.data })
  const moved = await recalculateOpenDeadlines()

  refresh()

  return { errors: {}, message: `Festivo añadido. ${movedMessage(moved)}` }
}
```

La página `app/festivos/page.tsx` lista los festivos del año elegido con un botón para quitarlos, y el formulario de `app/festivos/holiday-form.tsx` enseña el mensaje de la acción. En la captura he añadido una fiesta local de prueba el 2 de diciembre, y cinco de los plazos del ejemplo han cambiado de fecha.

![Pantalla de festivos de Sevilla con un festivo local recién añadido y los plazos recalculados](/images/posts/crear-software-despachos-abogados-nextjs/festivos.webp)

La pantalla de clientes sigue el mismo patrón que la de expedientes, con su buscador y su formulario de alta. La tienes completa en el repositorio.

## El aviso de cada mañana

Falta el correo. Crea `lib/mail.ts`, que manda los correos de verdad si hay una variable `SMTP_URL` y, si no, los escribe en la consola:

```ts
const transport = process.env.SMTP_URL
  ? nodemailer.createTransport(process.env.SMTP_URL)
  : nodemailer.createTransport({ jsonTransport: true })

export async function sendMail(message: { to: string; subject: string; text: string }) {
  await transport.sendMail({ from: process.env.MAIL_FROM ?? `${FIRM} <despacho@example.test>`, ...message })

  if (!process.env.SMTP_URL) {
    console.log(`Para: ${message.to}\nAsunto: ${message.subject}\n\n${message.text}\n`)
  }
}
```

Sin `SMTP_URL`, el transporte se crea con `jsonTransport`, y nodemailer se limita a convertir cada mensaje a JSON sin mandarlo. Por eso `sendMail()` escribe en ese caso el destinatario, el asunto y el texto en la consola, que es lo más práctico mientras se desarrolla.

En `lib/deadlines.ts`, la función que avisa a los abogados reúne los plazos que vencen en los próximos tres días hábiles, hoy o que siguen en el día de gracia, y los agrupa por abogado:

```ts
export async function remindLawyers(now?: { day: string; time: string }): Promise<number> {
  const holidays = await loadHolidays()
  const deadlines = await db.deadline.findMany({
    where: { completedAt: null },
    include: { matter: { include: { client: true, lawyer: true } } },
    orderBy: { dueOn: 'asc' },
  })

  const byLawyer = Map.groupBy(
    deadlines.filter((deadline) => REMIND.includes(deadlineState(deadline, holidays, now))),
    (deadline) => deadline.matter.lawyerId,
  )
```

Cada plazo se describe según su estado. No es lo mismo un plazo que vence el martes que uno que venció el viernes y aún se puede salvar el lunes:

```ts
const lines = list.map((deadline) => {
  const state = deadlineState(deadline, holidays, now)
  const until = `${dayLabel(filingDay(deadline.dueOn, holidays, deadline.urgent))} a las ${FILING_TIME}`
  const when = state === 'grace_day'
    ? `Venció el ${dayLabel(deadline.dueOn)}. Aún se puede presentar hasta el ${until}.`
    : state === 'due_today'
      ? `Vence hoy. Se puede presentar hasta el ${until}.`
      : `Vence el ${dayLabel(deadline.dueOn)}.`

  return `- ${deadline.matter.reference} · ${deadline.action} (${deadline.matter.client.name}). ${when}`
})
```

La función se lanza desde un script, `scripts/deadlines.ts`, pensado para el cron del servidor:

```ts
async function main() {
  console.log(`Avisos enviados: ${await remindLawyers()}.`)
}

main().finally(() => db.$disconnect())
```

Añade a tu `package.json` el script `"deadlines:remind": "tsx scripts/deadlines.ts"` y pruébalo:

```bash
npm run deadlines:remind
```

Con los datos de ejemplo cargados el 28 de noviembre de 2026, solo Javier Ortega tiene plazos a punto de vencer, y el correo que se escribe en la consola es este:

```
Buenos días, Javier Ortega:

- 2026/034 · Alegaciones requeridas por diligencia de ordenación (Comunidad de Propietarios Calle Feria 14). Venció el viernes 27 de noviembre. Aún se puede presentar hasta el lunes 30 de noviembre a las 15:00.
- 2026/040 · Alegaciones a la oposición a la ejecución (Aceitunas del Aljarafe, S.A.). Vence el martes 1 de diciembre.
```

Para que salga de lunes a viernes a las ocho, añade esta línea al `crontab` del servidor:

```
0 8 * * 1-5 cd /ruta/al/proyecto && npm run deadlines:remind
```

## Finalizando

Ya tienes un software para despachos de abogados con Next.js que lleva los clientes y los expedientes, calcula los vencimientos con las reglas de la LEC, recalcula los plazos cuando cambian los festivos y avisa a cada abogado por las mañanas. Antes de usarlo con plazos de verdad te faltarían algunas cosas:

- **Notificaciones electrónicas**: una notificación electrónica que nadie abre se da por hecha a los tres días, y el plazo empieza al día hábil siguiente ([art. 162.2](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a162)). Lo habitual es guardar la fecha de puesta a disposición y calcular con ella la de la notificación.
- **Plazos por meses o por años**: se cuentan de fecha a fecha (art. 133.3) y aquí no los hemos tratado.
- **Otras jurisdicciones**: la laboral y la contencioso-administrativa tienen sus propias reglas sobre agosto y sobre los días inhábiles.
- **Varios partidos judiciales**: si el despacho presenta escritos en juzgados de distintas localidades, cada expediente tiene que llevar los festivos locales de su juzgado.
- **Login y permisos**: las Server Actions son rutas públicas del servidor, así que cada una tiene que comprobar quién la llama antes de publicar la aplicación.

::: if-published post="generar-contratos-plantillas-nextjs"
La serie sigue en [este otro tutorial](/generar-contratos-plantillas-nextjs/), en el que el despacho genera desde cada expediente sus hojas de encargo y sus requerimientos en Word y en PDF a partir de plantillas.
:::

Si tu despacho necesita algo más que un ejemplo, con expedientes masivos, portal para los clientes o integración con la firma electrónica, en Kenodo nos dedicamos al [desarrollo de software de gestión para despachos de abogados](https://kenodo.com/es/industrias/legal/gestion-de-despachos).

Todo el código de este tutorial está en el [repositorio del software para despachos con Next.js en GitHub](https://github.com/neoguias/tutorial-software-despachos-nextjs).

Esto ha sido todo. Espero que este tutorial te haya resultado útil.
