---
title: "Cómo generar contratos en Word y PDF desde plantillas con Laravel"
slug: generar-contratos-plantillas-laravel
description: "Genera la hoja de encargo y un requerimiento de pago en Word y en PDF desde plantillas con variables, con PhpWord y Gotenberg, en un software para despachos hecho con Laravel."
date: 2026-12-04
category: laravel
tags: [livewire]
author: neeonez
draft: false
---

En este tutorial vamos a ver cómo generar contratos en Word y PDF desde plantillas con **Laravel**. Partiremos de un documento de Word con huecos como `${client_name}`, lo rellenaremos con los datos de un expediente y lo convertiremos a PDF, todo desde la ficha del asunto y sin copiar a mano un solo dato.

En un despacho se escriben muchos documentos casi iguales, en los que solo cambian el cliente, el asunto y cuatro cifras. Rehacerlos a partir del último que se envió es la forma más rápida de mandar una hoja de encargo con el NIF de otro cliente. Con una plantilla, el abogado sigue escribiendo y retocando el modelo en Word, que es donde está cómodo, y la aplicación pone los datos.

En [Crowd Legal](https://crowd.legal), el software que he creado para despachos de litigios, resolví los documentos de otra manera. Las plantillas se guardan por bloques, con cláusulas reutilizables, partes que se repiten y condiciones, y cuando un despacho sube uno de sus modelos en Word, un modelo de lenguaje lo convierte en esos bloques. Para un despacho que solo quiere rellenar sus modelos de siempre, la plantilla de Word que vamos a programar aquí es mucho más sencilla y le basta.

## Introducción

Trabajaremos sobre la aplicación de Arcos Abogados, un despacho inventado de Sevilla que ya tiene clientes, expedientes y plazos procesales. Le añadiremos estas piezas:

- **Plantillas**: dos documentos de Word con variables, la hoja de encargo profesional y un requerimiento extrajudicial de pago.
- **PhpWord**: la librería de PHP que abre la plantilla, cambia cada variable por su valor y repite las filas de la tabla de honorarios.
- **Gotenberg**: un servicio que se arranca con Docker y convierte el Word a PDF con LibreOffice.
- **Documentos**: una tabla con lo que se ha generado en cada expediente, un formulario para escribir lo que cambia en cada documento y la descarga en los dos formatos.

::: if-published post="crear-software-despachos-abogados-laravel"
Si no conoces la aplicación, la construimos paso a paso en [cómo crear un software para despachos de abogados con Laravel](/crear-software-despachos-abogados-laravel/), que es el tutorial del que parte este.
:::

Antes de continuar, te recomiendo tener ciertos conocimientos previos:

- **PHP**: [Guía definitiva de PHP](/php/).
- **Composer**: [Cómo agregar un paquete a Laravel con Composer](/como-agregar-paquete-laravel-composer/).
- **Docker**: [Tutorial de introducción a Docker](/tutorial-docker/).
- **Consola**: [Tutorial de introducción a la línea de comandos](/linea-de-comandos/).

El [código completo de este tutorial está en GitHub](https://github.com/neoguias/tutorial-contratos-plantillas-laravel). Al terminar, cada expediente tendrá sus documentos en Word y en PDF, listos para descargar.

![Documentos generados desde plantillas en la ficha de un expediente](/images/posts/generar-contratos-plantillas-laravel/documentos.webp)

## Parte del software para despachos

Si ya tienes la aplicación del despacho, puedes seguir en tu proyecto. Si no, clona su repositorio y déjala funcionando:

```bash
git clone https://github.com/neoguias/tutorial-software-despachos-laravel contratos
cd contratos
composer install
cp .env.example .env && php artisan key:generate
php artisan migrate --seed
npm install && npm run build
```

La aplicación ya conoce a los clientes, los expedientes y a los tres abogados del despacho. Para generar documentos le faltan las plantillas, el número de colegiación de cada abogado y los datos del despacho que van en el membrete.

## Escribe las plantillas en Word

Una plantilla es un documento de Word normal. Donde tenga que ir un dato, se escribe su nombre entre `${` y `}`, como `${client_name}` o `${matter_reference}`. Los nombres pueden ser los que quieras, siempre que luego uses los mismos en el código. La imagen de abajo es la hoja de encargo antes de rellenarla, con todos sus datos escritos como variables.

![Plantilla de Word de la hoja de encargo con las variables entre llaves](/images/posts/generar-contratos-plantillas-laravel/plantilla-word.webp)

La tabla de honorarios tiene una sola fila de actuaciones, con `${service}` y `${service_fee}`. PhpWord la repetirá una vez por cada actuación del encargo, así que la plantilla vale para una actuación o para diez.

Hay un detalle de Word que conviene conocer. Por dentro, Word guarda el texto en trozos, y si escribes una variable, la corriges a medias o le cambias el formato a una letra, puede quedar partida en varios trozos. A veces da la impresión de que Word juega al Tetris con tus variables. PhpWord lo arregla al abrir la plantilla, juntando los trozos de cada variable, pero el valor se queda con el formato del primero. Si una variable sale con una letra en negrita que no esperabas, bórrala y escríbela de nuevo de una vez.

Tienes las dos plantillas del tutorial en la carpeta `resources/templates` del repositorio, `engagement_letter.docx` y `payment_demand.docx`. Copia esa carpeta a tu proyecto o escribe las tuyas con las mismas variables.

### La hoja de encargo

El Estatuto General de la Abogacía pide que, antes de empezar a trabajar, el abogado dé al cliente cierta información, a ser posible en una hoja de encargo ([artículo 27](https://www.boe.es/buscar/act.php?id=BOE-A-2021-4568#a2-9)). Lo que tiene que contarle está en el [artículo 48](https://www.boe.es/buscar/act.php?id=BOE-A-2021-4568#a4-10), y la plantilla lo recoge así:

- **Quién lleva el asunto**: el nombre del abogado, su colegio y su número de colegiación, y los datos del despacho, con su CIF, su domicilio y un correo de contacto.
- **Honorarios y costes**: cada actuación con su precio, el IVA y el total, y la provisión de fondos que se entrega a cuenta.
- **Costas**: lo que supondría para el cliente que el juzgado le condenara en costas y su cuantía aproximada, que el artículo 48.4 pide expresamente.

El artículo 48.1 pide algunos datos más, como el NIF del abogado o, si el despacho es una sociedad, su forma y sus datos registrales. La plantilla lleva los esenciales para el ejemplo, y completar los demás es cuestión de añadir variables.

La [Ley Orgánica 5/2024, del Derecho de Defensa](https://www.boe.es/buscar/act.php?id=BOE-A-2024-23630#a1-7), añade que cualquier persona puede pedir que el encargo se formalice por escrito, con el presupuesto previo de honorarios y costes, y que, si se recogen datos personales, el documento lleve la información del artículo 13 del Reglamento General de Protección de Datos. La plantilla del tutorial trae un párrafo corto de protección de datos. En un despacho real, cámbialo por el texto completo que tengáis preparado y parte del modelo de hoja de encargo de tu colegio, porque el propio artículo 27 del Estatuto encarga a los colegios tener modelos.

Los honorarios llevan el IVA general del 21 %, el del [artículo 90 de la Ley del IVA](https://www.boe.es/buscar/act.php?id=BOE-A-1992-28740#a90).

### El requerimiento de pago

Es la carta con la que se reclama una deuda antes de ir al juzgado. Además de darle al deudor una última oportunidad de pagar, tiene un efecto jurídico que conviene recordar en la propia carta, porque la reclamación extrajudicial del acreedor interrumpe la prescripción ([artículo 1973 del Código Civil](https://www.boe.es/buscar/act.php?id=BOE-A-1889-4763#art1973)). Por eso se suele enviar de forma que quede constancia de que el deudor la ha recibido, por ejemplo con un burofax.

La plantilla pide al deudor la cantidad, el concepto, los días que tiene para pagar y la cuenta en la que hacerlo.

## Instala PhpWord

[PhpWord](https://github.com/PHPOffice/PHPWord) es una librería de PHP para leer y escribir documentos de Word. Tiene una clase, `TemplateProcessor`, pensada justo para esto. Abre un `.docx`, cambia las variables por valores, repite las filas de una tabla tantas veces como haga falta y guarda el resultado en otro fichero. Necesita las extensiones `zip` y `xml` de PHP, que vienen activadas en casi cualquier instalación.

Instálala con Composer:

```bash
composer require phpoffice/phpword
```

Al escribir este tutorial se instala la versión 1.4.0.

## Arranca Gotenberg

PhpWord también sabe guardar un documento en PDF, pero lo hace pasándolo primero a HTML, y por el camino se pierde parte del formato. Para que el PDF salga igual que el documento abierto en Word, lo mejor es que lo genere un procesador de textos de verdad.

[Gotenberg](https://gotenberg.dev) es un servicio que se arranca con Docker y convierte documentos a PDF por HTTP. Por dentro usa LibreOffice, así que entiende las tablas, los márgenes y las fuentes de un documento de Word. Le mandas el `.docx` en una petición y te devuelve el PDF.

Crea el archivo `compose.yaml` en la raíz del proyecto:

```yaml
name: neoguias_contracts_laravel

services:
  gotenberg:
    image: gotenberg/gotenberg:8
    ports:
      - '127.0.0.1:3401:3000'
```

El puerto 3000 del contenedor queda en el 3401 de tu equipo, y solo escucha en `127.0.0.1`, así que nadie de fuera puede usarlo. Arráncalo:

```bash
docker compose up -d
```

Para comprobar que está en marcha, pregúntale por su estado:

```bash
curl http://127.0.0.1:3401/health
```

Debería contestar con `"status":"up"` para LibreOffice. Al escribir este tutorial la imagen `gotenberg/gotenberg:8` es la versión 8.40.0.

La dirección va en `config/services.php`, junto a la de los demás servicios externos. En local es la del contenedor de `compose.yaml`:

```php
'gotenberg' => [
    'url' => env('GOTENBERG_URL', 'http://127.0.0.1:3401'),
],
```

Y en el `.env`, para poder cambiarla en producción:

```bash
GOTENBERG_URL=http://127.0.0.1:3401
```

## Guarda los documentos

Cada documento que se genere quedará guardado con su expediente, para poder descargarlo otra vez sin rellenar el formulario de nuevo.

### Crea la tabla

Crea la migración:

```bash
php artisan make:migration create_documents_table
```

Cada fila guarda la plantilla, los datos que se escribieron en el formulario y dónde están los dos ficheros:

```php
Schema::create('documents', function (Blueprint $table) {
    $table->id();
    $table->foreignId('matter_id')->constrained()->cascadeOnDelete();
    $table->string('template');
    $table->json('fields');
    $table->string('docx_path');
    $table->string('pdf_path')->nullable();
    $table->timestamps();
});
```

La ruta del PDF puede quedar vacía. Si Gotenberg no responde, el documento se guarda igual en Word y el PDF se genera más tarde.

### Crea el modelo

Crea el modelo con `php artisan make:model Document`. En `app/Models/Document.php`, la plantilla se convierte en un enum y los datos del formulario en un array:

```php
class Document extends Model
{
    protected $fillable = ['template', 'fields', 'docx_path', 'pdf_path'];

    protected function casts(): array
    {
        return [
            'template' => DocumentTemplate::class,
            'fields' => 'array',
        ];
    }

    public function matter(): BelongsTo
    {
        return $this->belongsTo(Matter::class);
    }

    public function filename(string $format): string
    {
        return $this->template->label().' '.str_replace('/', '-', $this->matter->reference).'.'.$format;
    }
}
```

El método `filename()` devuelve el nombre con el que se descarga cada documento, que es el de su plantilla seguido de la referencia del expediente, con las barras cambiadas por guiones.

En `app/Models/Matter.php`, añade la relación con los documentos del expediente, del más nuevo al más antiguo:

```php
public function documents(): HasMany
{
    return $this->hasMany(Document::class)->latest();
}
```

### Añade el número de colegiación

La hoja de encargo tiene que decir el número de colegiación del abogado que lleva el asunto, y la tabla de usuarios aún no lo tiene. Crea la migración con `php artisan make:migration add_bar_number_to_users_table`:

```php
Schema::table('users', function (Blueprint $table) {
    $table->string('bar_number', 20)->nullable()->after('email');
});
```

Añade `bar_number` a los campos rellenables de `app/Models/User.php` y dale un número a cada abogado en el seeder. En el repositorio, Lucía Arcos tiene el 4127, Javier Ortega el 5390 y Marta Ruiz el 6214, todos inventados.

### Pon los datos del despacho

El membrete y la hoja de encargo necesitan los datos del despacho. Añádelos a `config/firm.php`, junto al tipo de IVA:

```php
'tax_id' => 'B00000042',
'address' => 'Calle de los Plazos 14, 41004 Sevilla',
'email' => 'despacho@arcosabogados.test',
'bar' => 'Colegio de la Abogacía de Sevilla',

'vat_rate' => 21,
```

El CIF, el domicilio y el correo son los datos del despacho que pide el artículo 48.1 del Estatuto y, como el propio despacho, también son inventados.

### Crea el enum de las plantillas

En `app/Enums/DocumentTemplate.php`, cada caso es una plantilla, con su nombre para la interfaz y la ruta de su fichero de Word:

```php
enum DocumentTemplate: string
{
    case EngagementLetter = 'engagement_letter';
    case PaymentDemand = 'payment_demand';

    public function label(): string
    {
        return match ($this) {
            self::EngagementLetter => 'Hoja de encargo',
            self::PaymentDemand => 'Requerimiento de pago',
        };
    }

    public function path(): string
    {
        return resource_path("templates/{$this->value}.docx");
    }
}
```

Para añadir una plantilla nueva bastará con un caso más y su fichero en `resources/templates`.

## Rellena las plantillas

El trabajo lo hacen dos clases. Una habla con Gotenberg y la otra rellena las plantillas y guarda los ficheros. Las pondremos en la carpeta `app/Documents`.

### Habla con Gotenberg

Gotenberg recibe los ficheros en un formulario `multipart` en la ruta `/forms/libreoffice/convert` y contesta con el PDF. Con el cliente HTTP de Laravel es una sola petición. Crea el archivo `app/Documents/Gotenberg.php`:

```php
<?php

namespace App\Documents;

use Illuminate\Support\Facades\Http;

class Gotenberg
{
    public function toPdf(string $contents, string $filename): string
    {
        return Http::baseUrl(config('services.gotenberg.url'))
            ->timeout(60)
            ->attach('files', $contents, $filename)
            ->post('/forms/libreoffice/convert')
            ->throw()
            ->body();
    }
}
```

El `throw()` convierte una respuesta de error de Gotenberg en una excepción, igual que cuando no se puede conectar, y así el generador puede tratar los dos casos de la misma forma. El tiempo de espera es de 60 segundos porque un documento largo puede tardar en convertirse.

### Crea el generador

Crea el archivo `app/Documents/DocumentGenerator.php`, la clase que rellena la plantilla con los datos del expediente, del cliente y del abogado, la guarda y la convierte a PDF. Recibe el cliente de Gotenberg en el constructor, que Laravel inyecta solo:

```php
class DocumentGenerator
{
    public function __construct(private Gotenberg $gotenberg) {}
```

El método `generate()` recibe en `$fields` lo que se ha escrito en el formulario de la plantilla. Abre la plantilla, pone los datos comunes, rellena los propios de cada documento y guarda el resultado:

```php
public function generate(Matter $matter, DocumentTemplate $template, array $fields): Document
{
    $processor = new TemplateProcessor($template->path());
    $processor->setValues($this->commonValues($matter));

    match ($template) {
        DocumentTemplate::EngagementLetter => $this->fillEngagementLetter($processor, $fields),
        DocumentTemplate::PaymentDemand => $this->fillPaymentDemand($processor, $fields),
    };

    $temporary = $processor->save();
    $docxPath = "documents/{$matter->id}/".Str::uuid().'.docx';
    Storage::put($docxPath, file_get_contents($temporary));
    unlink($temporary);

    $document = $matter->documents()->create([
        'template' => $template,
        'fields' => $fields,
        'docx_path' => $docxPath,
    ]);

    $this->convert($document);

    return $document;
}
```

`TemplateProcessor` escribe el resultado en un fichero temporal y `save()` devuelve su ruta. Lo leemos, lo guardamos en `documents/{id del expediente}` con un nombre aleatorio y borramos el temporal. El disco por defecto, `local`, guarda los ficheros en `storage/app/private`, fuera de la carpeta pública, porque una hoja de encargo tiene datos personales y no debe tener una URL a la que llegue cualquiera.

Los datos comunes son las variables que llevan todas las plantillas, y salen del expediente, de su cliente, de su abogado y de la configuración:

```php
private function commonValues(Matter $matter): array
{
    return [
        'firm_name' => config('firm.name'),
        'firm_tax_id' => config('firm.tax_id'),
        'firm_address' => config('firm.address'),
        'firm_email' => config('firm.email'),
        'bar_name' => config('firm.bar'),
        'city' => config('firm.locality'),
        'date' => now()->isoFormat('D [de] MMMM [de] YYYY'),
        'matter_reference' => $matter->reference,
        'matter_title' => $matter->title,
        'procedure' => mb_strtolower($matter->procedure->label()),
        'client_name' => $matter->client->name,
        'client_tax_id' => $matter->client->tax_id ?: 'pendiente',
        'lawyer_name' => $matter->lawyer->name,
        'lawyer_bar_number' => $matter->lawyer->bar_number ?: 'pendiente',
    ];
}
```

Si falta el NIF del cliente o el número de colegiación del abogado, el documento dice «pendiente» en lugar de dejar un hueco, para que se vea al leerlo.

### Repite las filas de los honorarios

Para la tabla de honorarios, `cloneRowAndSetValues()` busca la fila en la que está `${service}`, la copia una vez por cada elemento del array y rellena cada copia con sus valores. Después solo quedan las variables sueltas de la base, el IVA, el total, la provisión de fondos y las costas aproximadas:

```php
private function fillEngagementLetter(TemplateProcessor $processor, array $fields): void
{
    $services = collect($fields['services']);
    $subtotal = $services->sum(fn (array $service) => (float) $service['fee']);
    $vat = round($subtotal * config('firm.vat_rate') / 100, 2);

    $processor->cloneRowAndSetValues('service', $services->map(fn (array $service) => [
        'service' => $service['concept'],
        'service_fee' => $this->money($service['fee']),
    ])->all());

    $processor->setValues([
        'subtotal' => $this->money($subtotal),
        'vat' => $this->money($vat),
        'total' => $this->money($subtotal + $vat),
        'retainer' => $this->money($fields['retainer']),
        'costs_estimate' => $this->money($fields['costs_estimate']),
    ]);
}
```

El IVA se redondea a dos decimales antes de sumarlo, para que el total del documento sea la suma exacta de las dos cifras que se ven en él.

### Rellena el requerimiento

El requerimiento solo tiene variables sueltas, así que basta con `setValues()`. Las cantidades pasan por `Number::currency()` con el idioma español, que escribe `18.450,75 €`:

```php
private function fillPaymentDemand(TemplateProcessor $processor, array $fields): void
{
    $processor->setValues([
        'debtor_name' => $fields['debtor_name'],
        'debtor_address' => $fields['debtor_address'],
        'amount' => $this->money($fields['amount']),
        'concept' => $fields['concept'],
        'payment_days' => (string) $fields['payment_days'],
        'payment_account' => $fields['payment_account'],
    ]);
}

private function money(float|int|string $amount): string
{
    return Number::currency((float) $amount, in: 'EUR', locale: 'es');
}
```

`Number::currency()` necesita la extensión `intl` de PHP.

### Convierte a PDF

El último paso de `generate()` es pedir el PDF:

```php
public function convert(Document $document): bool
{
    try {
        $pdf = $this->gotenberg->toPdf(Storage::get($document->docx_path), 'documento.docx');
    } catch (ConnectionException|RequestException) {
        return false;
    }

    $pdfPath = Str::replaceLast('.docx', '.pdf', $document->docx_path);
    Storage::put($pdfPath, $pdf);
    $document->update(['pdf_path' => $pdfPath]);

    return true;
}
```

Si Gotenberg está parado o contesta con un error, `convert()` devuelve `false` y el documento se queda solo en Word. Es público porque la ficha del expediente lo volverá a llamar desde un botón para generar el PDF más tarde.

## Pide los datos de cada documento

Lo que el abogado tiene que escribir cambia según la plantilla. En la hoja de encargo son las actuaciones con sus honorarios, la provisión de fondos y las costas aproximadas. En el requerimiento, el deudor, la cantidad, el concepto, los días para pagar y la cuenta. Los datos del despacho, del cliente y del expediente ya los tiene la aplicación, así que el formulario solo lleva los del documento. Crea el formulario de Livewire en `app/Livewire/Forms/DocumentForm.php`, con las propiedades de la hoja de encargo primero y las del requerimiento después:

```php
class DocumentForm extends Form
{
    public string $template = 'engagement_letter';

    public array $services = [['concept' => '', 'fee' => null]];

    public ?float $retainer = null;

    public ?float $costs_estimate = null;

    public string $debtor_name = '';

    public string $debtor_address = '';

    public ?float $amount = null;

    public string $concept = '';

    public int $payment_days = 10;

    public string $payment_account = '';

    protected function rules(): array
    {
        $rules = ['template' => ['required', Rule::enum(DocumentTemplate::class)]];

        return $rules + match (DocumentTemplate::tryFrom($this->template)) {
            DocumentTemplate::EngagementLetter => [
                'services' => ['required', 'array', 'min:1'],
                'services.*.concept' => ['required', 'string', 'max:160'],
                'services.*.fee' => ['required', 'numeric', 'min:0'],
                'retainer' => ['required', 'numeric', 'min:0'],
                'costs_estimate' => ['required', 'numeric', 'min:0'],
            ],
            DocumentTemplate::PaymentDemand => [
                'debtor_name' => ['required', 'string', 'max:160'],
                'debtor_address' => ['required', 'string', 'max:200'],
                'amount' => ['required', 'numeric', 'min:0.01'],
                'concept' => ['required', 'string', 'max:200'],
                'payment_days' => ['required', 'integer', 'min:1', 'max:90'],
                'payment_account' => ['required', 'string', 'max:34'],
            ],
            default => [],
        };
    }
```

Las reglas dependen de la plantilla elegida, con un `match` sobre el enum. `services.*.concept` valida cada fila de la tabla de honorarios, y `validate()` solo devuelve los campos con reglas, así que el documento guarda los datos de su plantilla y ninguno más.

Faltan los métodos para añadir y quitar actuaciones y el que guarda el documento:

```php
public function addService(): void
{
    $this->services[] = ['concept' => '', 'fee' => null];
}

public function removeService(int $index): void
{
    unset($this->services[$index]);
    $this->services = array_values($this->services);
}

public function store(Matter $matter, DocumentGenerator $generator): Document
{
    $data = $this->validate();
    $template = DocumentTemplate::from($data['template']);
    unset($data['template']);

    $document = $generator->generate($matter, $template, $data);

    $this->reset();

    return $document;
}
```

`array_values()` renumera las filas después de quitar una, porque los campos del formulario se llaman `services.0.concept`, `services.1.concept` y así sucesivamente.

## Añade los documentos a la ficha

Los documentos se generan y se descargan desde la ficha del expediente, la página `resources/views/pages/⚡matter.blade.php`.

### Las acciones

Añade el formulario como una propiedad más, `public DocumentForm $documentForm;`, junto al de los plazos. Después, la lista de documentos del expediente y los métodos que llama la vista:

```php
#[Computed]
public function documents()
{
    return $this->matter->documents()->get();
}

public function addService(): void
{
    $this->documentForm->addService();
}

public function removeService(int $index): void
{
    $this->documentForm->removeService($index);
}

public function createDocument(DocumentGenerator $generator): void
{
    $document = $this->documentForm->store($this->matter, $generator);

    $this->closeModal('new-document');

    $document->pdf_path
        ? $this->notify("{$document->template->label()} lista en Word y en PDF.")
        : $this->notify("{$document->template->label()} lista en Word. El PDF no se ha podido generar.", 'warning');
}

public function convert(int $documentId, DocumentGenerator $generator): void
{
    $document = $this->matter->documents()->findOrFail($documentId);

    $generator->convert($document)
        ? $this->notify('PDF generado.')
        : $this->notify('Gotenberg sigue sin responder. Inténtalo dentro de un rato.', 'error');
}
```

Livewire inyecta el `DocumentGenerator` en los métodos igual que Laravel en un controlador. El aviso de Wiretoast dice si el documento está en los dos formatos o solo en Word.

### La lista

Debajo de los plazos va la lista de documentos, con un enlace para cada formato y el botón «Generar PDF» cuando falta:

```blade
<div class="mt-8 mb-3 flex items-center">
    <h2 class="mr-auto text-lg font-semibold">Documentos</h2>
    <button type="button" x-on:click="Wiremodal.open('new-document')" class="rounded bg-indigo-700 px-3 py-1.5 text-sm font-medium text-white hover:bg-indigo-800">Nuevo documento</button>
</div>
<ul class="divide-y divide-slate-100 rounded-lg border border-slate-200 bg-white">
    @forelse ($this->documents as $document)
        <li wire:key="document-{{ $document->id }}" class="flex flex-wrap items-center gap-3 px-4 py-3 text-sm">
            <div class="mr-auto">
                <div class="font-medium">{{ $document->template->label() }}</div>
                <div class="text-xs text-slate-500">{{ $document->created_at->isoFormat('D [de] MMMM [a las] HH:mm') }}</div>
            </div>
            <a href="{{ route('documents.download', [$document, 'docx']) }}" class="rounded border border-slate-300 px-2 py-1 text-xs hover:bg-slate-50">Word</a>
            @if ($document->pdf_path)
                <a href="{{ route('documents.download', [$document, 'pdf']) }}" class="rounded border border-slate-300 px-2 py-1 text-xs hover:bg-slate-50">PDF</a>
            @else
                <button wire:click="convert({{ $document->id }})" class="rounded border border-amber-300 px-2 py-1 text-xs text-amber-800 hover:bg-amber-50">Generar PDF</button>
            @endif
        </li>
    @empty
        <li class="px-4 py-3 text-sm text-slate-500">Todavía no se ha generado ningún documento.</li>
    @endforelse
</ul>
```

### El formulario

El formulario va en un modal de Wiremodal, como los de alta del primer tutorial. El selector de la plantilla usa `wire:model.live`, para que al cambiarla aparezcan sus campos. La parte de la hoja de encargo pinta una fila por actuación:

```blade
<x-wiremodal name="new-document" title="Nuevo documento" size="3xl" as="form" wire:submit="createDocument">
    <x-slot:body>
        <label class="block text-sm">Plantilla
            <select wire:model.live="documentForm.template" class="mt-1 w-full rounded border border-slate-300 px-2 py-1.5">
                @foreach (DocumentTemplate::cases() as $case)
                    <option value="{{ $case->value }}">{{ $case->label() }}</option>
                @endforeach
            </select>
        </label>
        <p class="mt-2 text-xs text-slate-500">Los datos del despacho, de {{ $matter->client->name }} y de {{ $matter->lawyer->name }} se rellenan solos.</p>

        @if ($documentForm->template === 'engagement_letter')
            <h3 class="mt-5 mb-2 text-sm font-semibold">Actuaciones y honorarios (sin IVA)</h3>
            @foreach ($documentForm->services as $index => $service)
                <div wire:key="service-{{ $index }}" class="mb-2 flex gap-2">
                    <input wire:model="documentForm.services.{{ $index }}.concept" placeholder="Redacción y presentación de la demanda" class="flex-1 rounded border border-slate-300 px-2 py-1.5 text-sm">
                    <input type="number" step="0.01" wire:model="documentForm.services.{{ $index }}.fee" placeholder="€" class="w-28 rounded border border-slate-300 px-2 py-1.5 text-sm">
                    @if (count($documentForm->services) > 1)
                        <button type="button" wire:click="removeService({{ $index }})" class="px-1 text-slate-400 hover:text-red-700" aria-label="Quitar actuación">×</button>
                    @endif
                </div>
                @error("documentForm.services.{$index}.concept") <span class="text-xs text-red-600">{{ $message }}</span> @enderror
                @error("documentForm.services.{$index}.fee") <span class="text-xs text-red-600">{{ $message }}</span> @enderror
            @endforeach
            <button type="button" wire:click="addService" class="text-sm text-indigo-700 hover:underline">+ Añadir actuación</button>

            <div class="mt-4 grid gap-4 sm:grid-cols-2">
                <label class="text-sm">Provisión de fondos (€)
                    <input type="number" step="0.01" wire:model="documentForm.retainer" class="mt-1 w-full rounded border border-slate-300 px-2 py-1.5">
                    @error('documentForm.retainer') <span class="text-xs text-red-600">{{ $message }}</span> @enderror
                </label>
                <label class="text-sm">Costas si se pierde, aproximadas (€)
                    <input type="number" step="0.01" wire:model="documentForm.costs_estimate" class="mt-1 w-full rounded border border-slate-300 px-2 py-1.5">
                    @error('documentForm.costs_estimate') <span class="text-xs text-red-600">{{ $message }}</span> @enderror
                </label>
            </div>
        @else
```

Los campos del requerimiento siguen el mismo patrón, uno por cada dato, y los tienes completos en el repositorio. El pie del modal desactiva el botón mientras se genera el documento:

```blade
    <x-slot:footer>
        <button type="button" data-wm-dismiss class="rounded border border-slate-300 px-4 py-2 text-sm hover:bg-slate-50">Cancelar</button>
        <button class="rounded bg-indigo-700 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-800" wire:loading.attr="disabled" wire:target="createDocument">
            <span wire:loading.remove wire:target="createDocument">Generar documento</span>
            <span wire:loading wire:target="createDocument">Generando…</span>
        </button>
    </x-slot:footer>
</x-wiremodal>
```

## Descarga los documentos

Los ficheros están en el disco privado, así que se descargan a través de un controlador. Créalo con `php artisan make:controller DownloadDocument --invokable`:

```php
class DownloadDocument extends Controller
{
    public function __invoke(Document $document, string $format): StreamedResponse
    {
        $path = $format === 'pdf' ? $document->pdf_path : $document->docx_path;

        abort_unless($path && Storage::exists($path), 404);

        return Storage::download($path, $document->filename($format));
    }
}
```

`Storage::download()` le pone al fichero un nombre que se entiende, como `Hoja de encargo 2026-031.pdf`, en lugar del nombre aleatorio con el que está guardado. La ruta, en `routes/web.php`, solo acepta los dos formatos:

```php
Route::get('/documentos/{document}.{format}', DownloadDocument::class)->whereIn('format', ['docx', 'pdf'])->name('documents.download');
```

Si la aplicación va a estar en un servidor, protege esta ruta con autenticación antes de nada. En el tutorial no hay usuarios que inicien sesión, igual que en el resto de la aplicación del despacho.

## Pruébalo

Entra en un expediente, pulsa «Nuevo documento» y rellena las actuaciones del encargo, cada una con sus honorarios sin IVA.

![Formulario de una hoja de encargo con tres actuaciones y sus honorarios](/images/posts/generar-contratos-plantillas-laravel/nuevo-documento.webp)

Con tres actuaciones de 1.200, 450 y 600 €, la hoja de encargo sale con una base de 2.250 €, un IVA de 472,50 € y un total de 2.722,50 €, todo en una página.

![Hoja de encargo generada en PDF con los datos del despacho, del cliente y los honorarios](/images/posts/generar-contratos-plantillas-laravel/hoja-de-encargo.webp)

El requerimiento de pago se rellena igual, con los datos del deudor.

![Requerimiento de pago generado en PDF a partir de su plantilla](/images/posts/generar-contratos-plantillas-laravel/requerimiento-de-pago.webp)

En mi equipo, con Gotenberg ya arrancado, cada documento tarda entre 130 y 250 milisegundos en generarse, PDF incluido. El Word de la hoja de encargo ocupa 8,6 KB y su PDF, 52 KB.

Para ver qué pasa cuando Gotenberg falla, páralo con `docker compose stop` y genera otro documento. Se guarda en Word, el aviso dice que el PDF no se ha podido generar y en la lista aparece el botón para intentarlo de nuevo.

![Documento guardado solo en Word con el botón para generar el PDF cuando Gotenberg no responde](/images/posts/generar-contratos-plantillas-laravel/sin-gotenberg.webp)

Arráncalo con `docker compose start`, pulsa «Generar PDF» y el enlace al PDF aparece en su lugar.

## Tests

Los tests no necesitan Gotenberg. Con `Http::fake()`, la petición de conversión devuelve un PDF de mentira, y con `Storage::fake()` los documentos se guardan en un disco de prueba. Crea la clase del test:

```bash
php artisan make:test DocumentTest --phpunit
```

Para comprobar lo que hay dentro de un Word basta con abrirlo como lo que es, un fichero ZIP, y leer el texto de `word/document.xml`. Este test genera una hoja de encargo con dos actuaciones desde la ficha y busca en el documento los datos del cliente, del abogado y los totales:

```php
public function test_the_engagement_letter_is_filled_with_the_matter_and_the_fees(): void
{
    $this->fakeGotenberg();
    $matter = $this->matter();

    Livewire::test('pages::matter', ['matter' => $matter])
        ->set('documentForm.template', 'engagement_letter')
        ->set('documentForm.services.0', ['concept' => 'Redacción de la demanda', 'fee' => 1200])
        ->call('addService')
        ->set('documentForm.services.1', ['concept' => 'Asistencia al juicio', 'fee' => 600])
        ->set('documentForm.retainer', 800)
        ->set('documentForm.costs_estimate', 1800)
        ->call('createDocument')
        ->assertHasNoErrors();

    $document = $matter->documents()->first();
    $text = $this->docxText($document->docx_path);

    $this->assertStringContainsString('Talleres Giralda, S.L., con NIF B00000018', $text);
    $this->assertStringContainsString('Lucía Arcos, con el número de colegiación 4127', $text);
    $this->assertStringContainsString('Asistencia al juicio', $text);
    $this->assertStringContainsString('1.800,00', $text);
    $this->assertStringContainsString('378,00', $text);
    $this->assertStringContainsString('2.178,00', $text);
    $this->assertStringNotContainsString('${', $text);
    $this->assertSame('%PDF-1.7 de prueba', Storage::get($document->pdf_path));
}
```

Las dos actuaciones suman una base de 1.800 €, con 378 € de IVA al 21 % y un total de 2.178 €.

Comprobar que no queda ningún `${` en el texto asegura que no se ha quedado ninguna variable sin rellenar, como pasaría si una plantilla usa un nombre que el código no conoce.

Otro test simula que Gotenberg falla la primera vez y responde la segunda, con `Http::fakeSequence()`:

```php
public function test_without_gotenberg_the_word_file_is_kept_and_the_pdf_can_be_retried(): void
{
    $matter = $this->matter();

    Http::fakeSequence('*/forms/libreoffice/convert')
        ->pushFailedConnection('Gotenberg no responde')
        ->push('%PDF-1.7 de prueba');

    $component = Livewire::test('pages::matter', ['matter' => $matter])
        ->set('documentForm.template', 'payment_demand')
        ->set('documentForm.debtor_name', 'Construcciones Itálica, S.L.')
        ->set('documentForm.debtor_address', 'Calle del Ejemplo 3, 41020 Sevilla')
        ->set('documentForm.amount', 950)
        ->set('documentForm.concept', 'la factura 2026-114')
        ->set('documentForm.payment_account', 'ES00 0000 0000 0000 0000 0000')
        ->call('createDocument');

    $document = $matter->documents()->first();
    $this->assertTrue(Storage::exists($document->docx_path));
    $this->assertNull($document->pdf_path);

    $component->call('convert', $document->id);

    $this->assertNotNull($document->fresh()->pdf_path);
}
```

En el repositorio hay seis tests de los documentos. Además de estos dos, comprueban el requerimiento de pago, que la hoja de encargo necesita al menos una actuación y el nombre de la descarga. El sexto convierte una plantilla con el Gotenberg de verdad y se salta si no está arrancado. Junto con los del primer tutorial son 23, y se ejecutan con:

```bash
php artisan test
```

## Finalizando

Ya tienes un software para despachos que genera la hoja de encargo y los requerimientos de pago en Word y en PDF desde plantillas, con los datos de cada expediente. Si quieres llevarlo más lejos, estas serían las mejoras más útiles:

- **Firma electrónica**: mandar la hoja de encargo al cliente para que la firme desde el móvil y guardar el documento firmado en el expediente.
- **Plantillas desde la aplicación**: que el despacho suba sus propios modelos de Word sin tocar el código, por ejemplo con [Laracrate](https://github.com/edulazaro/laracrate) para guardar los ficheros.
- **Más documentos**: escritos de trámite, burofaxes o los informes al cliente sobre el estado del asunto, que son una plantilla más cada uno.
- **Una cola**: generar los documentos en un job de Laravel, para que un documento largo no haga esperar a nadie.
- **Versiones**: guardar qué versión de la plantilla se usó en cada documento, para saber qué condiciones firmó cada cliente.

Si en tu despacho necesitas que los documentos salgan solos de los datos de cada expediente, en Kenodo desarrollamos [automatización de documentos para despachos](https://kenodo.com/es/industrias/legal/automatizacion-de-documentos) a medida.

::: if-published post="generar-contratos-plantillas-nextjs"
Si trabajas con React, tienes estos mismos documentos hechos con Next.js en [cómo generar contratos en Word y PDF desde plantillas con Next.js](/generar-contratos-plantillas-nextjs/).
:::

Recuerda que tienes todo el código en el [repositorio de los contratos en GitHub](https://github.com/neoguias/tutorial-contratos-plantillas-laravel).

Esto ha sido todo. Espero que este tutorial te haya resultado útil.
