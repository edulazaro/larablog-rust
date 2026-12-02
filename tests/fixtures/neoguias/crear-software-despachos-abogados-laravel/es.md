---
title: "Cómo crear un software para despachos de abogados con Laravel"
slug: crear-software-despachos-abogados-laravel
description: "Crea con Laravel y Livewire un software para despachos con clientes, expedientes y plazos procesales calculados según la LEC, con agenda de vencimientos y aviso diario por email."
date: 2026-11-29T00:00:00+01:00
category: laravel
tags: [livewire]
author: neeonez
draft: false
---

En este tutorial vamos a ver cómo crear un **software para despachos de abogados con Laravel**. Llevará los clientes y los expedientes del despacho, y en cada expediente los plazos procesales que corren. Al apuntar una notificación, la aplicación calculará el día en que vence el plazo con las reglas de la Ley de Enjuiciamiento Civil, saltándose los fines de semana, los festivos, agosto y la Navidad, y cada mañana avisará por email a cada abogado de lo que está a punto de vencer.

Como ejemplo crearemos la aplicación de Arcos Abogados, un despacho inventado de Sevilla con tres abogados. Las pantallas las haremos con Livewire 4, que es lo que uso para casi todos los paneles internos, así que escribiremos todo en PHP y Blade, sin montar un frontend aparte. Para la tabla, los formularios en ventana, el calendario, los avisos y el buscador usaremos cinco paquetes que he publicado yo mismo.

Los plazos también son una de las piezas centrales de [Crowd Legal](https://crowd.legal), el software que he creado para despachos que llevan litigios individuales, masivos y colectivos. Allí el vencimiento se calcula con los festivos judiciales de cada comunidad autónoma, y la aplicación avisa a los usuarios a medida que se acerca. Lo que vamos a construir aquí es una versión reducida de esa misma idea.

## Introducción

En un despacho que lleva asuntos en los juzgados, el miedo de todos los días es que se pase un plazo. Contar veinte días hábiles a mano parece sencillo hasta que por el medio se cruzan un puente, la Navidad o un festivo local, y basta con equivocarse en uno para presentar tarde una contestación a la demanda. Por eso el cómputo no debería depender de la memoria de nadie. Lo haremos en código, con tests, y la aplicación tendrá cinco pantallas:

- **Agenda**: los plazos sin presentar de los próximos quince días, agrupados por el día en que vencen y coloreados según lo que queda.
- **Expedientes**: el listado de asuntos con su buscador, el abogado que lleva cada uno y su próximo plazo.
- **Ficha del expediente**: los datos del asunto y sus plazos, con un formulario que calcula el vencimiento antes de guardarlo.
- **Clientes**: los particulares y las empresas del despacho.
- **Festivos**: los días que no cuentan para los plazos, donde se añaden cada año los festivos locales.

Antes de continuar, te recomiendo tener ciertos conocimientos previos:

- **PHP**: [Guía definitiva de PHP](/php/).
- **HTML**: [Guía definitiva de HTML](/html/).
- **Consola**: [Tutorial de introducción a la línea de comandos](/linea-de-comandos/).
- **Tailwind**: [Cómo instalar Tailwind en Laravel](/instalar-tailwind-laravel/), aunque Laravel 13 ya lo trae configurado.
- **Livewire**: si nunca lo has usado, el [CRM inmobiliario con Laravel](/crear-crm-inmobiliario-laravel/) es otro proyecto hecho con los mismos paquetes y la misma forma de trabajar.

::: if-published post="crear-software-despachos-abogados-nextjs"
Si tu equipo trabaja con React, tienes esta misma aplicación hecha con Next.js y TypeScript en [cómo crear un software para despachos de abogados con Next.js](/crear-software-despachos-abogados-nextjs/).
:::

Puedes consultar el [código de la aplicación que vamos a crear en GitHub](https://github.com/neoguias/tutorial-software-despachos-laravel). Al terminar, la agenda tendrá este aspecto.

![Agenda de plazos procesales de un despacho de abogados creada con Laravel y Livewire](/images/posts/crear-software-despachos-abogados-laravel/agenda.webp)

## Cómo se cuentan los plazos procesales

Antes de escribir una línea de código conviene tener claras las reglas, porque la aplicación no hará otra cosa que seguirlas. Para un despacho que trabaja en lo civil están en la [Ley de Enjuiciamiento Civil](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323), y son cuatro:

- **Se empieza a contar el día siguiente**: el plazo arranca el día siguiente a la notificación y el último día cuenta entero ([artículo 133.1](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a133)).
- **Los días inhábiles no cuentan**: en los plazos señalados por días se saltan los inhábiles ([artículo 133.2](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a133)). Son inhábiles los sábados y domingos, los festivos nacionales, autonómicos y locales, todos los días del 24 de diciembre al 6 de enero y todo el mes de agosto ([artículo 130.2](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a130)).
- **Las actuaciones urgentes no paran**: en ellas agosto es hábil ([artículo 131.3](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a131)) y solo se saltan los fines de semana y los festivos, así que la Navidad también cuenta.
- **Hay un día de gracia**: un escrito sujeto a plazo se puede presentar hasta las 15:00 del día hábil siguiente al vencimiento ([artículo 135.5](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a135)).

La inhabilidad de toda la Navidad es reciente, porque la introdujo la [Ley Orgánica 14/2022](https://www.boe.es/buscar/act.php?id=BOE-A-2022-21800), de 22 de diciembre. Si tienes una hoja de cálculo antigua para contar plazos, revísala.

Veamos un ejemplo con el calendario de Sevilla. Si te notifican un recurso de reposición el viernes 27 de noviembre de 2026, los cinco días hábiles son del lunes 30 al viernes 4 de diciembre, así que el plazo vence el día 4. El día de gracia sería el lunes 7, pero el 7 y el 8 de diciembre son festivos en Andalucía, así que el escrito se puede presentar hasta el miércoles 9 a las 15:00.

La aplicación calculará plazos civiles señalados en días, que son la gran mayoría. Dejaremos fuera los plazos por meses o años, que se cuentan de fecha a fecha, y las notificaciones electrónicas que se dan por hechas cuando pasan tres días sin abrirlas ([artículo 162.2](https://www.boe.es/buscar/act.php?id=BOE-A-2000-323#a162)). En el campo de la notificación se apunta el día en que se tiene por hecha.

## Instalación de Laravel y Livewire

Empezaremos por crear el proyecto, instalar Livewire y los paquetes de la interfaz, y dejar el idioma y la hora en español.

### Crea un proyecto con Laravel

Crea un proyecto nuevo con Laravel 13 y entra en su carpeta:

```bash
composer create-project laravel/laravel:^13.0 despacho
cd despacho
```

Laravel 13 usa SQLite por defecto y deja creada la base de datos, así que no necesitas instalar ningún servidor de bases de datos para seguir el tutorial. También trae Tailwind configurado con Vite.

### Instala Livewire

Livewire permite crear pantallas interactivas escribiendo solo PHP y Blade. Cuando el usuario cambia un filtro o pulsa un botón, Livewire llama al servidor y vuelve a pintar solo la parte de la página que ha cambiado. Instala la versión 4 con Composer:

```bash
composer require livewire/livewire:^4.4
```

Cada pantalla de la aplicación será un componente de un solo archivo, con la clase PHP arriba y la vista Blade debajo, guardado en `resources/views/pages`.

### Instala los paquetes de la interfaz

Cualquier panel de gestión necesita tablas, formularios en ventana, un calendario y avisos. En lugar de programarlos otra vez, usaremos cinco de mis paquetes:

- **[Wiretables](https://edulazaro.com/portfolio/wiretables)**: componentes de Blade para tablas que se leen bien también en el móvil, con un menú de acciones en cada fila.
- **[Wiremodal](https://edulazaro.com/portfolio/wiremodal)**: ventanas modales que se abren desde JavaScript o desde Livewire. En ellas irán los formularios de alta de expedientes y clientes.
- **[Wirepicker](https://edulazaro.com/portfolio/wirepicker)**: un selector de fechas con el calendario en español. Lo usaremos para que el abogado vea, al elegir la fecha de una notificación, qué días son inhábiles.
- **[Wiretoast](https://edulazaro.com/portfolio/wiretoast)**: los avisos que aparecen en una esquina de la pantalla, que cualquier componente lanza con `$this->notify()`.
- **[Larasearch](https://edulazaro.com/portfolio/larasearch)**: búsqueda de texto sobre la propia base de datos, sin tener que instalar un motor de búsqueda. No distingue mayúsculas ni tildes, así que «rocio» encuentra a Rocío.

Instálalos con Composer:

```bash
composer require edulazaro/wiretables edulazaro/wiremodal edulazaro/wirepicker edulazaro/wiretoast edulazaro/larasearch
```

Larasearch trae una migración propia, que se ejecutará con las nuestras. Los otros cuatro traen sus estilos, que se añaden al archivo `resources/css/app.css`:

```css
@import 'tailwindcss';

@import '../../vendor/edulazaro/wiretables/resources/css/wiretables-core.css' layer(components);
@import '../../vendor/edulazaro/wiretables/resources/css/themes/megaflow.css' layer(components);
@import '../../vendor/edulazaro/wiremodal/resources/css/wiremodal.css' layer(components);
@import '../../vendor/edulazaro/wirepicker/resources/css/wirepicker.css' layer(components);
@import '../../vendor/edulazaro/wiretoast/resources/css/wiretoast.css' layer(components);

@source '../../vendor/laravel/framework/src/Illuminate/Pagination/resources/views/*.blade.php';
@source '../../storage/framework/views/*.php';

@theme {
    --font-sans: 'Instrument Sans', ui-sans-serif, system-ui, sans-serif, 'Apple Color Emoji', 'Segoe UI Emoji',
        'Segoe UI Symbol', 'Noto Color Emoji';
}

@layer components {
    [data-wire-theme="megaflow"] {
        --wire-accent: var(--color-indigo-700);
    }
}
```

Las importaciones van en la capa `components` de Tailwind para que las clases que les pongamos ganen a los estilos de los paquetes. Megaflow es uno de los temas que comparten, de fondo blanco, y la última regla cambia su azul por el añil del despacho.

Los scripts van en `resources/js/app.js`. Wiretables no necesita el suyo, porque su menú funciona con Alpine, que ya viene con Livewire:

```js
import '../../vendor/edulazaro/wiremodal/resources/js/wiremodal.js';
import '../../vendor/edulazaro/wirepicker/resources/js/wirepicker.js';
import '../../vendor/edulazaro/wiretoast/resources/js/wiretoast.js';
```

### Configura el idioma y la hora

Edita el archivo `.env` para darle nombre a la aplicación y usar el español:

```ini
APP_NAME="Arcos Abogados"
APP_LOCALE=es
```

Los vencimientos dependen del día en que estemos, así que Laravel tiene que trabajar con la hora del despacho. Cambia la zona horaria en `config/app.php`:

```php
'timezone' => 'Europe/Madrid',
```

Laravel no incluye los mensajes de validación en español. En lugar de instalar un paquete de traducciones, crea el archivo `lang/es/validation.php` solo con los mensajes que usan nuestros formularios. Debajo van los nombres de los campos, que puedes copiar del repositorio:

```php
<?php

return [
    'required' => 'Rellena :attribute.',
    'integer' => ':Attribute tiene que ser un número entero.',
    'boolean' => ':Attribute tiene que ser sí o no.',
    'min' => ['numeric' => ':Attribute tiene que ser como mínimo :min.'],
    'max' => [
        'numeric' => ':Attribute no puede pasar de :max.',
        'string' => ':Attribute no puede tener más de :max caracteres.',
    ],
    'unique' => ':Attribute ya está en uso.',
    'enum' => 'Elige :attribute de la lista.',
    'exists' => 'Elige :attribute de la lista.',
    'email' => 'Ese email no es válido.',
    'date' => ':Attribute no es una fecha válida.',
    'before_or_equal' => ':Attribute no puede ser posterior a hoy.',
```

El correo de cada mañana usa la plantilla de Laravel, que tiene un par de frases en inglés. Su traducción va en `lang/es.json`:

```json
{
    "If you're having trouble clicking the \":actionText\" button, copy and paste the URL below\ninto your web browser:": "Si el botón «:actionText» no funciona, copia esta dirección en el navegador:",
    "All rights reserved.": "Todos los derechos reservados."
}
```

## La base de datos

La aplicación guarda cuatro cosas, que son los clientes, los expedientes, los plazos de cada expediente y los festivos. Los abogados serán los usuarios de Laravel, que ya tienen su tabla.

### Crea los enums

Varios campos solo admiten unos valores concretos, como el tipo de procedimiento o el ámbito de un festivo. Los guardaremos como enums de PHP, cada uno con su texto en español. Crea el archivo `app/Enums/ProcedureType.php`:

```php
<?php

namespace App\Enums;

enum ProcedureType: string
{
    case Ordinary = 'ordinary';
    case Verbal = 'verbal';
    case PaymentOrder = 'payment_order';
    case Enforcement = 'enforcement';

    public function label(): string
    {
        return match ($this) {
            self::Ordinary => 'Juicio ordinario',
            self::Verbal => 'Juicio verbal',
            self::PaymentOrder => 'Monitorio',
            self::Enforcement => 'Ejecución',
        };
    }
}
```

Del mismo modo, crea `app/Enums/ClientKind.php` con los particulares y las empresas, y `app/Enums/MatterStatus.php` con los expedientes abiertos y archivados. El de los festivos, en `app/Enums/HolidayScope.php`, toma los nombres de la comunidad y la localidad de la configuración del despacho:

```php
<?php

namespace App\Enums;

enum HolidayScope: string
{
    case National = 'national';
    case Regional = 'regional';
    case Local = 'local';

    public function label(): string
    {
        return match ($this) {
            self::National => 'Nacional',
            self::Regional => config('firm.region'),
            self::Local => config('firm.locality'),
        };
    }
}
```

### Guarda los datos del despacho

Los datos que no cambian, como el nombre del despacho o los plazos más habituales, van en un archivo de configuración. Crea `config/firm.php`:

```php
<?php

return [

    'name' => 'Arcos Abogados',

    'region' => 'Andalucía',
    'locality' => 'Sevilla',

    'agenda_days' => 15,
    'reminder_business_days' => 3,

    'presets' => [
        ['action' => 'Contestación a la demanda (juicio ordinario)', 'days' => 20, 'article' => '404.1'],
        ['action' => 'Contestación a la demanda (juicio verbal)', 'days' => 10, 'article' => '438.1'],
        ['action' => 'Pago u oposición en el monitorio', 'days' => 20, 'article' => '815.1'],
        ['action' => 'Recurso de reposición', 'days' => 5, 'article' => '452.1'],
        ['action' => 'Recurso de apelación', 'days' => 20, 'article' => '458.1'],
        ['action' => 'Oposición a la ejecución', 'days' => 10, 'article' => '556.1'],
    ],

];
```

La comunidad y la localidad son las de la sede del despacho, porque los festivos autonómicos y locales que cuentan para los plazos son los del juzgado en el que se presentan los escritos. `agenda_days` son los días naturales que enseña la agenda, y `reminder_business_days` los días hábiles de margen con los que avisa el correo de cada mañana.

En `presets` van los trámites más habituales de un despacho de civil, cada uno con sus días hábiles y el artículo de la LEC que los fija. Así, quien lo elija en el formulario sabe de dónde salen los días, y si un día cambia la ley sabes qué línea tocar.

### Crea las tablas

Crea las cuatro migraciones, en este orden porque los expedientes dependen de los clientes y los plazos de los expedientes:

```bash
php artisan make:migration create_clients_table
php artisan make:migration create_matters_table
php artisan make:migration create_deadlines_table
php artisan make:migration create_holidays_table
```

La tabla de clientes guarda el tipo de cliente, su NIF y cómo contactar con él. La columna que añade `searchable()` es la de Larasearch, donde el paquete guarda el texto normalizado por el que se busca:

```php
Schema::create('clients', function (Blueprint $table) {
    $table->id();
    $table->string('name');
    $table->string('kind');
    $table->string('tax_id', 20)->nullable();
    $table->string('email')->nullable();
    $table->string('phone', 30)->nullable();
    $table->searchable();
    $table->timestamps();
});
```

Cada expediente tiene un número interno, como 2026/031, su cliente, el abogado responsable y, cuando ya está en los tribunales, el juzgado y el número de autos:

```php
Schema::create('matters', function (Blueprint $table) {
    $table->id();
    $table->string('reference', 20)->unique();
    $table->string('title');
    $table->foreignId('client_id')->constrained();
    $table->foreignId('user_id')->constrained();
    $table->string('procedure');
    $table->string('court')->nullable();
    $table->string('case_number', 30)->nullable();
    $table->string('status')->default('open');
    $table->searchable();
    $table->timestamps();
});
```

Un plazo guarda lo que hay que presentar, el día de la notificación, los días hábiles y si es urgente. El vencimiento se calcula al guardarlo y se guarda también, para poder ordenar y filtrar la agenda con una consulta normal:

```php
Schema::create('deadlines', function (Blueprint $table) {
    $table->id();
    $table->foreignId('matter_id')->constrained()->cascadeOnDelete();
    $table->string('action');
    $table->date('notified_on');
    $table->unsignedSmallInteger('days');
    $table->boolean('urgent')->default(false);
    $table->date('due_on');
    $table->timestamp('completed_at')->nullable();
    $table->timestamps();
});
```

Los festivos solo necesitan la fecha, el nombre y el ámbito:

```php
Schema::create('holidays', function (Blueprint $table) {
    $table->id();
    $table->date('date')->unique();
    $table->string('name');
    $table->string('scope');
    $table->timestamps();
});
```

### Crea los modelos

Crea el modelo de los clientes en `app/Models/Client.php`. La propiedad `$searchable` le dice a Larasearch qué campos encuentra el buscador:

```php
<?php

namespace App\Models;

use App\Enums\ClientKind;
use EduLazaro\Larasearch\Concerns\HasSearch;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

class Client extends Model
{
    use HasSearch;

    protected $fillable = ['name', 'kind', 'tax_id', 'email', 'phone'];

    protected array $searchable = ['name', 'tax_id', 'email'];

    protected function casts(): array
    {
        return [
            'kind' => ClientKind::class,
        ];
    }

    public function matters(): HasMany
    {
        return $this->hasMany(Matter::class);
    }
}
```

El modelo de los expedientes, en `app/Models/Matter.php`, también busca por el nombre del cliente. La relación `nextDeadline()` usa `ofMany()` para traer solo el plazo abierto que vence antes, que es el que enseñaremos en el listado:

```php
<?php

namespace App\Models;

use App\Enums\MatterStatus;
use App\Enums\ProcedureType;
use EduLazaro\Larasearch\Concerns\HasSearch;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasOne;

class Matter extends Model
{
    use HasSearch;

    protected $fillable = ['reference', 'title', 'client_id', 'user_id', 'procedure', 'court', 'case_number', 'status'];

    protected $attributes = ['status' => 'open'];

    protected array $searchable = ['reference', 'title', 'case_number', 'client.name'];

    protected function casts(): array
    {
        return [
            'procedure' => ProcedureType::class,
            'status' => MatterStatus::class,
        ];
    }

    public function client(): BelongsTo
    {
        return $this->belongsTo(Client::class);
    }

    public function lawyer(): BelongsTo
    {
        return $this->belongsTo(User::class, 'user_id');
    }

    public function deadlines(): HasMany
    {
        return $this->hasMany(Deadline::class)->orderBy('due_on');
    }

    public function nextDeadline(): HasOne
    {
        return $this->hasOne(Deadline::class)->ofMany(['due_on' => 'min'], fn ($query) => $query->whereNull('completed_at'));
    }
}
```

La propiedad `$attributes` da a cada expediente nuevo el estado abierto desde que se crea, antes incluso de guardarlo, así que su estado nunca está vacío.

El de los festivos, en `app/Models/Holiday.php`, convierte la fecha en un objeto de Carbon:

```php
<?php

namespace App\Models;

use App\Enums\HolidayScope;
use Illuminate\Database\Eloquent\Model;

class Holiday extends Model
{
    protected $fillable = ['date', 'name', 'scope'];

    protected function casts(): array
    {
        return [
            'date' => 'date',
            'scope' => HolidayScope::class,
        ];
    }
}
```

Por último, añade al modelo `User` la relación con los expedientes de los que es responsable cada abogado:

```php
public function matters(): HasMany
{
    return $this->hasMany(Matter::class);
}
```

## El calendario judicial

Esta es la pieza central de la aplicación. Una clase que, a partir de los festivos, dice si un día es hábil, cuándo vence un plazo y hasta cuándo se puede presentar el escrito. No guarda nada ni depende de Livewire, así que se puede probar con fechas sueltas.

### Crea la clase del calendario

Crea el archivo `app/Support/JudicialCalendar.php`, que aplicará las reglas de la LEC que vimos al principio. El constructor recibe los festivos como un array con la fecha y el nombre, y `fromDatabase()` lo construye con los que hay en la tabla:

```php
<?php

namespace App\Support;

use App\Models\Holiday;
use Carbon\CarbonImmutable;
use Carbon\CarbonInterface;

final class JudicialCalendar
{
    public function __construct(private readonly array $holidays = []) {}

    public static function fromDatabase(): self
    {
        return new self(
            Holiday::all()->mapWithKeys(fn (Holiday $holiday) => [$holiday->date->toDateString() => $holiday->name])->all()
        );
    }
```

El método `closedReason()` devuelve por qué un día no es hábil, o `null` si lo es. Fuera de las actuaciones urgentes, agosto y la Navidad ya son inhábiles enteros, así que se comprueban antes que los festivos. Gracias a eso, el formulario dirá que el 25 de diciembre no cuenta por estar en Navidad, sin repetirlo como festivo:

```php
public function closedReason(CarbonInterface $day, bool $urgent = false): ?string
{
    if ($day->isSaturday()) {
        return 'Sábado';
    }

    if ($day->isSunday()) {
        return 'Domingo';
    }

    if (! $urgent && $day->month === 8) {
        return 'Agosto';
    }

    if (! $urgent && (($day->month === 12 && $day->day >= 24) || ($day->month === 1 && $day->day <= 6))) {
        return 'Del 24 de diciembre al 6 de enero';
    }

    return $this->holidays[$day->toDateString()] ?? null;
}
```

Fíjate en que, en las actuaciones urgentes, los festivos siguen sin contar. El artículo 133.2 dice que en esos plazos agosto no es inhábil y que solo se excluyen los sábados, los domingos y los festivos, así que la Navidad cuenta.

Con eso, contar un plazo es avanzar día a día desde el día siguiente a la notificación, como dice el artículo 133.1, e ir sumando los hábiles hasta llegar a los que pide el plazo:

```php
public function isBusinessDay(CarbonInterface $day, bool $urgent = false): bool
{
    return $this->closedReason($day, $urgent) === null;
}

public function dueDate(CarbonInterface $notifiedOn, int $days, bool $urgent = false): CarbonImmutable
{
    $day = CarbonImmutable::instance($notifiedOn)->startOfDay();
    $counted = 0;

    while ($counted < $days) {
        $day = $day->addDay();

        if ($this->isBusinessDay($day, $urgent)) {
            $counted++;
        }
    }

    return $day;
}
```

Como solo se suman días hábiles, el vencimiento siempre cae en uno de ellos, y no hace falta aplicar la regla del artículo 133.4, que traslada al siguiente hábil los plazos que acaban en día inhábil.

El día de gracia es el primer día hábil después del vencimiento, a las 15:00:

```php
public function nextBusinessDay(CarbonInterface $day, bool $urgent = false): CarbonImmutable
{
    $next = CarbonImmutable::instance($day)->startOfDay()->addDay();

    while (! $this->isBusinessDay($next, $urgent)) {
        $next = $next->addDay();
    }

    return $next;
}

public function filingDeadline(CarbonInterface $dueOn, bool $urgent = false): CarbonImmutable
{
    return $this->nextBusinessDay($dueOn, $urgent)->setTime(15, 0);
}
```

Quedan dos métodos de apoyo. El primero cuenta los días hábiles que faltan hasta el vencimiento, para saber si un plazo vence pronto. El segundo devuelve los días inhábiles de un periodo con su motivo, para pintarlos en el calendario del formulario:

```php
public function businessDaysUntil(CarbonInterface $today, CarbonInterface $dueOn, bool $urgent = false): int
{
    $day = CarbonImmutable::instance($today)->startOfDay();
    $count = 0;

    while ($day->lt($dueOn)) {
        $day = $day->addDay();

        if ($this->isBusinessDay($day, $urgent)) {
            $count++;
        }
    }

    return $count;
}

public function closedDaysBetween(CarbonInterface $from, CarbonInterface $to, bool $urgent = false): array
{
    $closed = [];

    for ($day = CarbonImmutable::instance($from)->startOfDay(); $day->lte($to); $day = $day->addDay()) {
        if ($reason = $this->closedReason($day, $urgent)) {
            $closed[$day->toDateString()] = $reason;
        }
    }

    return $closed;
}
```

### Crea el modelo de los plazos

Un plazo puede estar en seis situaciones, y cada una se verá de un color en la agenda. Guárdalas en el enum `app/Enums/DeadlineState.php`:

```php
<?php

namespace App\Enums;

enum DeadlineState: string
{
    case Done = 'done';
    case Missed = 'missed';
    case GraceDay = 'grace_day';
    case DueToday = 'due_today';
    case Soon = 'soon';
    case Pending = 'pending';

    public function label(): string
    {
        return match ($this) {
            self::Done => 'Presentado',
            self::Missed => 'Vencido',
            self::GraceDay => 'Día de gracia',
            self::DueToday => 'Vence hoy',
            self::Soon => 'Vence pronto',
            self::Pending => 'En plazo',
        };
    }
}
```

El día de gracia no es solo el día siguiente al vencimiento. Si un plazo vence un viernes, el sábado y el domingo todavía se puede presentar el escrito hasta el lunes a las 15:00, así que el estado depende de si ya ha pasado esa hora, no de qué día es.

Crea el modelo en `app/Models/Deadline.php`. El método `state()` decide la situación del plazo en un momento dado, y `recalculate()` vuelve a calcular el vencimiento cuando cambian los festivos:

```php
<?php

namespace App\Models;

use App\Enums\DeadlineState;
use App\Support\JudicialCalendar;
use Carbon\CarbonImmutable;
use Carbon\CarbonInterface;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

class Deadline extends Model
{
    protected $fillable = ['action', 'notified_on', 'days', 'urgent', 'due_on', 'completed_at'];

    protected function casts(): array
    {
        return [
            'notified_on' => 'date',
            'due_on' => 'date',
            'urgent' => 'boolean',
            'completed_at' => 'datetime',
        ];
    }

    public function matter(): BelongsTo
    {
        return $this->belongsTo(Matter::class);
    }

    public function scopePending(Builder $query): void
    {
        $query->whereNull('completed_at');
    }

    public function recalculate(JudicialCalendar $calendar): bool
    {
        $this->due_on = $calendar->dueDate($this->notified_on, $this->days, $this->urgent);

        if (! $this->isDirty('due_on')) {
            return false;
        }

        $this->save();

        return true;
    }

    public static function recalculatePending(): int
    {
        $calendar = JudicialCalendar::fromDatabase();

        return static::pending()->get()->filter->recalculate($calendar)->count();
    }

    public function filingDeadline(JudicialCalendar $calendar): CarbonImmutable
    {
        return $calendar->filingDeadline($this->due_on, $this->urgent);
    }

    public function state(JudicialCalendar $calendar, ?CarbonInterface $now = null): DeadlineState
    {
        $now = CarbonImmutable::instance($now ?? now());

        if ($this->completed_at) {
            return DeadlineState::Done;
        }

        if ($now->isSameDay($this->due_on)) {
            return DeadlineState::DueToday;
        }

        if ($now->gt($this->due_on)) {
            return $now->lt($this->filingDeadline($calendar)) ? DeadlineState::GraceDay : DeadlineState::Missed;
        }

        return $calendar->businessDaysUntil($now, $this->due_on, $this->urgent) <= config('firm.reminder_business_days')
            ? DeadlineState::Soon
            : DeadlineState::Pending;
    }
}
```

Al dar de alta un festivo local, los plazos abiertos que pasan por ese día se alargan uno, y `recalculate()` dice si la fecha ha cambiado. `recalculatePending()` devuelve cuántos plazos se han movido, y lo usaremos en la pantalla de festivos. El método `isDirty()` compara la fecha nueva con la guardada, así que un plazo que no se mueve ni se vuelve a guardar.

### Carga los festivos

Los festivos nacionales y autonómicos los publica cada año la Dirección General de Trabajo en el BOE, con una tabla en la que cada comunidad marca los suyos. Los de Sevilla son la columna de Andalucía de las resoluciones de [2026](https://www.boe.es/buscar/doc.php?id=BOE-A-2025-21667) y de [2027](https://www.boe.es/buscar/doc.php?id=BOE-A-2026-21254). Los locales salen en el boletín de cada comunidad, y los de Sevilla para 2026 son el Miércoles de Feria y el Corpus Christi.

Crea el seeder `database/seeders/HolidaySeeder.php`. La lista de festivos nacionales, que es larga, la puedes copiar del repositorio. Los autonómicos, los locales y la forma de guardarlos quedan así:

```php
$regional = [
    '2026-02-28' => 'Día de Andalucía',
    '2027-03-01' => 'Día de Andalucía',
];

$local = [
    '2026-04-22' => 'Miércoles de Feria',
    '2026-06-04' => 'Corpus Christi',
];

foreach ([HolidayScope::National->value => $national, HolidayScope::Regional->value => $regional, HolidayScope::Local->value => $local] as $scope => $holidays) {
    foreach ($holidays as $date => $name) {
        Holiday::create(['date' => $date, 'name' => $name, 'scope' => $scope]);
    }
}
```

Cuando escribo este tutorial, la Junta de Andalucía todavía no ha publicado los festivos locales de 2027. Por eso la aplicación tendrá una pantalla para añadirlos, y lo mismo tendrá que hacer un despacho de verdad cada año.

### Carga datos de ejemplo

El seeder principal crea tres abogados, seis clientes inventados y sus expedientes. Para que la agenda siempre tenga algo que enseñar, cada plazo se notifica unos días antes de hoy y su vencimiento se calcula con el calendario:

```php
foreach ($matters as [$client, $lawyer, $reference, $title, $procedure, $court, $caseNumber, $deadlines]) {
    $matter = Matter::create([
        'reference' => $reference,
        'title' => $title,
        'client_id' => $client->id,
        'user_id' => $lawyer->id,
        'procedure' => $procedure,
        'court' => $court,
        'case_number' => $caseNumber,
    ]);

    foreach ($deadlines as [$action, $daysAgo, $days]) {
        $notifiedOn = today()->subDays($daysAgo);

        $matter->deadlines()->create([
            'action' => $action,
            'notified_on' => $notifiedOn,
            'days' => $days,
            'due_on' => $calendar->dueDate($notifiedOn, $days),
        ]);
    }
}
```

Puedes copiar el seeder completo del repositorio. Después, crea las tablas y carga los datos:

```bash
php artisan migrate --seed
```

### Comprueba el cómputo

Antes de pasar a las pantallas, prueba el calendario desde la consola con `php artisan tinker`. Con el ejemplo del recurso notificado el 27 de noviembre:

```php
> App\Support\JudicialCalendar::fromDatabase()->dueDate(Carbon\Carbon::parse("2026-11-27"), 5)->toDateString();
= "2026-12-04"

> App\Support\JudicialCalendar::fromDatabase()->filingDeadline(Carbon\Carbon::parse("2026-12-04"))->format("d/m/Y H:i");
= "09/12/2026 15:00"
```

Y si la notificación llega el 18 de diciembre, los cinco días se reparten entre el 21, el 22 y el 23 de diciembre y el 7 y el 8 de enero:

```php
> App\Support\JudicialCalendar::fromDatabase()->dueDate(Carbon\Carbon::parse("2026-12-18"), 5)->toDateString();
= "2027-01-08"
```

## Las pantallas del despacho

Con el cómputo resuelto, el resto de la aplicación es mostrar los datos y dejar que el abogado los cambie.

### Crea el layout

Todas las pantallas comparten la cabecera con el nombre del despacho y el menú. Crea el archivo `resources/views/layouts/app.blade.php`:

```blade
<!DOCTYPE html>
<html lang="es" data-wire-theme="megaflow">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>{{ $title ?? 'Despacho' }} · {{ config('firm.name') }}</title>
    @fonts
    @vite(['resources/css/app.css', 'resources/js/app.js'])
</head>
<body class="min-h-screen bg-slate-50 text-slate-800">
    <header class="border-b border-slate-200 bg-white">
        <nav class="mx-auto flex max-w-6xl items-center gap-6 px-4 py-3">
            <span class="font-semibold text-indigo-700">{{ config('firm.name') }}</span>
            <a href="{{ route('agenda') }}" wire:navigate class="text-sm hover:text-indigo-700" wire:current.exact="font-semibold text-indigo-700">Agenda</a>
            <a href="{{ route('matters') }}" wire:navigate class="text-sm hover:text-indigo-700" wire:current="font-semibold text-indigo-700">Expedientes</a>
            <a href="{{ route('clients') }}" wire:navigate class="text-sm hover:text-indigo-700" wire:current="font-semibold text-indigo-700">Clientes</a>
            <a href="{{ route('holidays') }}" wire:navigate class="text-sm hover:text-indigo-700" wire:current="font-semibold text-indigo-700">Festivos</a>
        </nav>
    </header>

    <main class="mx-auto max-w-6xl px-4 py-8">
        {{ $slot }}
    </main>

    <x-wiretoast theme="megaflow" />
</body>
</html>
```

La directiva `@fonts` carga la fuente Instrument Sans, que Vite descarga al compilar. El atributo `wire:current` marca el enlace de la pantalla en la que estás, y en la agenda lleva `.exact` porque su dirección es `/` y si no estaría marcada en todas.

### Crea las rutas

Cada ruta apunta a un componente de la carpeta `pages`. Edita el archivo `routes/web.php`:

```php
<?php

use Illuminate\Support\Facades\Route;

Route::livewire('/', 'pages::agenda')->name('agenda');
Route::livewire('/expedientes', 'pages::matters')->name('matters');
Route::livewire('/expedientes/{matter}', 'pages::matter')->name('matter');
Route::livewire('/clientes', 'pages::clients')->name('clients');
Route::livewire('/festivos', 'pages::holidays')->name('holidays');
```

### Crea la agenda

La agenda es la pantalla que el despacho abrirá cada mañana. Trae los plazos sin presentar que vencen en los próximos quince días, más los que ya vencieron sin marcarse como presentados, y los agrupa por día. Crea el componente `resources/views/pages/⚡agenda.blade.php`:

```blade
<?php

use App\Enums\DeadlineState;
use App\Models\Deadline;
use App\Models\User;
use App\Support\JudicialCalendar;
use Livewire\Attributes\Computed;
use Livewire\Attributes\Title;
use Livewire\Attributes\Url;
use Livewire\Component;

new #[Title('Agenda')] class extends Component
{
    #[Url]
    public string $lawyer = '';

    #[Computed]
    public function calendar(): JudicialCalendar
    {
        return JudicialCalendar::fromDatabase();
    }

    #[Computed]
    public function lawyers()
    {
        return User::orderBy('name')->get();
    }

    #[Computed]
    public function deadlines()
    {
        return Deadline::pending()
            ->with(['matter.client', 'matter.lawyer'])
            ->when($this->lawyer, fn ($query) => $query->whereRelation('matter', 'user_id', $this->lawyer))
            ->where('due_on', '<=', today()->addDays(config('firm.agenda_days')))
            ->orderBy('due_on')
            ->get();
    }

    public function complete(int $deadlineId): void
    {
        $deadline = Deadline::with('matter')->findOrFail($deadlineId);
        $deadline->update(['completed_at' => now()]);

        $this->notify("{$deadline->action} de {$deadline->matter->reference}, presentado.");
    }
};
?>

<div>
    <div class="mb-6 flex flex-wrap items-center gap-3">
        <div class="mr-auto">
            <h1 class="text-2xl font-semibold">Agenda</h1>
            <p class="text-sm text-slate-500">Plazos sin presentar hasta el {{ today()->addDays(config('firm.agenda_days'))->isoFormat('D [de] MMMM') }}.</p>
        </div>

        <select wire:model.live="lawyer" class="rounded border border-slate-300 px-2 py-1.5 text-sm">
            <option value="">Todo el despacho</option>
            @foreach ($this->lawyers as $user)
                <option value="{{ $user->id }}">{{ $user->name }}</option>
            @endforeach
        </select>
    </div>

    @forelse ($this->deadlines->groupBy(fn ($deadline) => $deadline->due_on->toDateString()) as $day => $deadlines)
        <section wire:key="day-{{ $day }}" class="mb-6">
            <h2 class="mb-2 text-sm font-semibold uppercase tracking-wide text-slate-500">
                Vencen el {{ \Illuminate\Support\Carbon::parse($day)->isoFormat('dddd D [de] MMMM') }}
            </h2>
            <ul class="divide-y divide-slate-100 rounded-lg border border-slate-200 bg-white">
                @foreach ($deadlines as $deadline)
                    @php($state = $deadline->state($this->calendar))
                    <li wire:key="deadline-{{ $deadline->id }}" class="flex flex-wrap items-center gap-3 px-4 py-3 text-sm">
                        <span @class([
                            'w-36 shrink-0 rounded-full px-2 py-0.5 text-center text-xs font-medium',
                            'bg-red-100 text-red-800' => in_array($state, [DeadlineState::DueToday, DeadlineState::GraceDay, DeadlineState::Missed]),
                            'bg-amber-100 text-amber-800' => $state === DeadlineState::Soon,
                            'bg-slate-100 text-slate-600' => $state === DeadlineState::Pending,
                        ])>{{ $state->label() }}</span>
                        <div class="mr-auto min-w-0">
                            <div class="font-medium">{{ $deadline->action }}@if ($deadline->urgent) <span class="text-xs font-normal text-red-700">· urgente</span>@endif</div>
                            <div class="text-xs text-slate-500">
                                <a href="{{ route('matter', $deadline->matter) }}" wire:navigate class="text-indigo-700 hover:underline">{{ $deadline->matter->reference }}</a>
                                · {{ $deadline->matter->client->name }} · {{ $deadline->matter->lawyer->name }}
                            </div>
                            @if ($state === DeadlineState::GraceDay)
                                <div class="text-xs text-red-700">Aún se puede presentar hasta el {{ $deadline->filingDeadline($this->calendar)->isoFormat('dddd D [a las] HH:mm') }} (art. 135.5 LEC).</div>
                            @endif
                        </div>
                        <button wire:click="complete({{ $deadline->id }})" class="rounded border border-slate-300 px-2 py-1 text-xs hover:bg-slate-50">Presentado</button>
                    </li>
                @endforeach
            </ul>
        </section>
    @empty
        <p class="text-slate-500">No hay plazos pendientes en los próximos días.</p>
    @endforelse
</div>
```

Los plazos vencidos no desaparecen hasta que alguien los marca como presentados, así que el que se haya escapado seguirá arriba del todo, en rojo. Cuando un plazo está en el día de gracia, la agenda dice hasta cuándo se puede presentar.

### Crea el formulario de expedientes

Los formularios de Livewire se pueden sacar a una clase propia con sus campos y su validación. Crea `app/Livewire/Forms/MatterForm.php`:

```php
<?php

namespace App\Livewire\Forms;

use App\Enums\ProcedureType;
use App\Models\Matter;
use Illuminate\Validation\Rule;
use Livewire\Form;

class MatterForm extends Form
{
    public string $reference = '';

    public string $title = '';

    public ?int $client_id = null;

    public ?int $user_id = null;

    public string $procedure = 'ordinary';

    public string $court = '';

    public string $case_number = '';

    protected function rules(): array
    {
        return [
            'reference' => ['required', 'string', 'max:20', Rule::unique('matters', 'reference')],
            'title' => ['required', 'string', 'max:160'],
            'client_id' => ['required', Rule::exists('clients', 'id')],
            'user_id' => ['required', Rule::exists('users', 'id')],
            'procedure' => ['required', Rule::enum(ProcedureType::class)],
            'court' => ['nullable', 'string', 'max:120'],
            'case_number' => ['nullable', 'string', 'max:30'],
        ];
    }

    public static function nextReference(): string
    {
        $year = now()->year;
        $last = Matter::where('reference', 'like', "{$year}/%")->max('reference');
        $sequence = $last ? (int) str($last)->after('/')->toString() + 1 : 1;

        return sprintf('%d/%03d', $year, $sequence);
    }

    public function store(): Matter
    {
        $matter = Matter::create($this->validate());

        $this->reset();

        return $matter;
    }
}
```

El método `nextReference()` propone el siguiente número del año. Como los números tienen tres cifras con ceros a la izquierda, el mayor alfabéticamente es también el último.

### Crea el listado de expedientes

El listado usa Wiretables y filtra por texto, por abogado y por estado. Crea el componente `resources/views/pages/⚡matters.blade.php`, que empieza por la clase:

```blade
<?php

use App\Enums\MatterStatus;
use App\Enums\ProcedureType;
use App\Livewire\Forms\MatterForm;
use App\Models\Client;
use App\Models\Matter;
use App\Models\User;
use App\Support\JudicialCalendar;
use Livewire\Attributes\Computed;
use Livewire\Attributes\Title;
use Livewire\Attributes\Url;
use Livewire\Component;

new #[Title('Expedientes')] class extends Component
{
    #[Url]
    public string $search = '';

    #[Url]
    public string $lawyer = '';

    #[Url]
    public string $status = 'open';

    public MatterForm $form;

    public function mount(): void
    {
        $this->form->reference = MatterForm::nextReference();
    }

    #[Computed]
    public function calendar(): JudicialCalendar
    {
        return JudicialCalendar::fromDatabase();
    }

    #[Computed]
    public function matters()
    {
        return Matter::query()
            ->with(['client', 'lawyer', 'nextDeadline'])
            ->searchText($this->search)
            ->when($this->lawyer, fn ($query) => $query->where('user_id', $this->lawyer))
            ->when($this->status, fn ($query) => $query->where('status', $this->status))
            ->orderByDesc('reference')
            ->get();
    }

    #[Computed]
    public function lawyers()
    {
        return User::orderBy('name')->get();
    }

    #[Computed]
    public function clients()
    {
        return Client::orderBy('name')->get();
    }

    public function save(): void
    {
        $matter = $this->form->store();

        $this->form->reference = MatterForm::nextReference();
        $this->closeModal('new-matter');
        $this->notify("Expediente {$matter->reference} abierto.");
    }

    public function setStatus(int $matterId, string $status): void
    {
        $matter = Matter::findOrFail($matterId);
        $matter->update(['status' => MatterStatus::from($status)]);

        $this->notify("{$matter->reference}: ".mb_strtolower($matter->status->label()).'.', 'info');
    }
};
?>
```

Debajo va la vista, con los filtros, la tabla y el menú de cada fila para archivar o reabrir el expediente:

```blade
<div>
    <div class="mb-6 flex flex-wrap items-center gap-3">
        <h1 class="mr-auto text-2xl font-semibold">Expedientes</h1>

        <input type="search" wire:model.live.debounce.300ms="search" placeholder="Buscar expediente, autos o cliente"
            class="w-72 rounded border border-slate-300 px-2 py-1.5 text-sm">

        <select wire:model.live="lawyer" class="rounded border border-slate-300 px-2 py-1.5 text-sm">
            <option value="">Todos los abogados</option>
            @foreach ($this->lawyers as $user)
                <option value="{{ $user->id }}">{{ $user->name }}</option>
            @endforeach
        </select>

        <select wire:model.live="status" class="rounded border border-slate-300 px-2 py-1.5 text-sm">
            <option value="">Abiertos y archivados</option>
            @foreach (MatterStatus::cases() as $case)
                <option value="{{ $case->value }}">{{ $case->label() }}s</option>
            @endforeach
        </select>

        <button type="button" x-on:click="Wiremodal.open('new-matter')" class="rounded bg-indigo-700 px-3 py-2 text-sm font-medium text-white hover:bg-indigo-800">
            Nuevo expediente
        </button>
    </div>

    <x-wiretable>
        <x-slot:head>
            <x-wiretable.th>Expediente</x-wiretable.th>
            <x-wiretable.th hide="lg" shrink>Procedimiento</x-wiretable.th>
            <x-wiretable.th hide="md" shrink>Abogado</x-wiretable.th>
            <x-wiretable.th shrink>Próximo plazo</x-wiretable.th>
            <x-wiretable.th actions />
        </x-slot:head>

        @forelse ($this->matters as $matter)
            <x-wiretable.row :href="route('matter', $matter)" navigate wire:key="matter-{{ $matter->id }}">
                <x-wiretable.td>
                    <x-wiretable.primary :title="$matter->title" :subtitle="$matter->reference.' · '.$matter->client->name" />
                </x-wiretable.td>
                <x-wiretable.td hide="lg" shrink>
                    {{ $matter->procedure->label() }}
                    @if ($matter->case_number)
                        <div class="text-xs text-slate-500">Autos {{ $matter->case_number }}</div>
                    @endif
                </x-wiretable.td>
                <x-wiretable.td hide="md" shrink>{{ $matter->lawyer->name }}</x-wiretable.td>
                <x-wiretable.td shrink>
                    @if ($matter->nextDeadline)
                        {{ $matter->nextDeadline->due_on->isoFormat('D MMM YYYY') }}
                        <div class="text-xs text-slate-500">{{ $matter->nextDeadline->state($this->calendar)->label() }}</div>
                    @else
                        <span class="text-slate-400">Sin plazos</span>
                    @endif
                </x-wiretable.td>
                <x-wiretable.td actions>
                    <x-wiretable.menu :label="'Acciones de '.$matter->reference">
                        <x-wiretable.menu-item :href="route('matter', $matter)">Ver expediente</x-wiretable.menu-item>
                        <x-wiretable.menu-separator />
                        @if ($matter->status === MatterStatus::Open)
                            <x-wiretable.menu-item wire:click="setStatus({{ $matter->id }}, 'closed')">Archivar</x-wiretable.menu-item>
                        @else
                            <x-wiretable.menu-item wire:click="setStatus({{ $matter->id }}, 'open')">Reabrir</x-wiretable.menu-item>
                        @endif
                    </x-wiretable.menu>
                </x-wiretable.td>
            </x-wiretable.row>
        @empty
            <x-wiretable.empty colspan="5">No hay expedientes con esa búsqueda.</x-wiretable.empty>
        @endforelse
    </x-wiretable>
```

Y al final, la ventana con el formulario de alta:

```blade
<x-wiremodal name="new-matter" title="Nuevo expediente" size="3xl" as="form" wire:submit="save">
    <x-slot:body>
        <div class="grid gap-4 sm:grid-cols-4">
            <label class="text-sm">Número
                <input wire:model="form.reference" class="mt-1 w-full rounded border border-slate-300 px-2 py-1.5">
                @error('form.reference') <span class="text-xs text-red-600">{{ $message }}</span> @enderror
            </label>
            <label class="text-sm sm:col-span-3">Asunto
                <input wire:model="form.title" class="mt-1 w-full rounded border border-slate-300 px-2 py-1.5">
                @error('form.title') <span class="text-xs text-red-600">{{ $message }}</span> @enderror
            </label>
```

Los demás campos, que son el cliente, el abogado, el procedimiento, los autos y el juzgado, siguen el mismo esquema y los tienes en el [repositorio](https://github.com/neoguias/tutorial-software-despachos-laravel/tree/main/resources/views/pages). La ventana se cierra con sus dos botones:

```blade
        </div>
    </x-slot:body>
    <x-slot:footer>
        <button type="button" data-wm-dismiss class="rounded border border-slate-300 px-4 py-2 text-sm hover:bg-slate-50">Cancelar</button>
        <button class="rounded bg-indigo-700 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-800">Abrir expediente</button>
    </x-slot:footer>
</x-wiremodal>
```

Con el atributo `as="form"`, Wiremodal convierte la ventana en un formulario, así que el botón de guardar envía el `wire:submit` sin más. El listado queda así.

![Listado de expedientes con su próximo plazo en un software para despachos creado con Laravel y Wiretables](/images/posts/crear-software-despachos-abogados-laravel/expedientes.webp)

Al pulsar «Nuevo expediente», la ventana ya trae propuesto el número que toca.

![Formulario de alta de un expediente en una ventana de Wiremodal](/images/posts/crear-software-despachos-abogados-laravel/nuevo-expediente.webp)

### Crea la ficha del expediente

En la ficha se apuntan los plazos. Su formulario permite elegir uno de los plazos habituales de la configuración, que rellena el trámite y los días. Crea `app/Livewire/Forms/DeadlineForm.php`:

```php
<?php

namespace App\Livewire\Forms;

use App\Models\Deadline;
use App\Models\Matter;
use App\Support\JudicialCalendar;
use Illuminate\Support\Carbon;
use Livewire\Form;

class DeadlineForm extends Form
{
    public string $preset = '';

    public string $action = '';

    public string $notified_on = '';

    public ?int $days = null;

    public bool $urgent = false;

    protected function rules(): array
    {
        return [
            'action' => ['required', 'string', 'max:160'],
            'notified_on' => ['required', 'date', 'before_or_equal:today'],
            'days' => ['required', 'integer', 'min:1', 'max:365'],
            'urgent' => ['boolean'],
        ];
    }

    public function applyPreset(): void
    {
        $preset = config('firm.presets')[$this->preset] ?? null;

        if ($preset) {
            $this->action = $preset['action'];
            $this->days = $preset['days'];
        }
    }

    public function store(Matter $matter, JudicialCalendar $calendar): Deadline
    {
        $data = $this->validate();

        $deadline = $matter->deadlines()->create([
            ...$data,
            'due_on' => $calendar->dueDate(Carbon::parse($data['notified_on']), $data['days'], $data['urgent']),
        ]);

        $this->reset();

        return $deadline;
    }
}
```

La regla `before_or_equal:today` impide apuntar una notificación que todavía no ha llegado. Al guardar, el formulario calcula el vencimiento con el calendario que le pasa la ficha.

Crea el componente `resources/views/pages/⚡matter.blade.php`. La clase tiene el cálculo que se enseña antes de guardar, en la propiedad calculada `preview`, que se vuelve a calcular cada vez que cambia un campo del formulario:

```blade
<?php

use App\Enums\DeadlineState;
use App\Livewire\Forms\DeadlineForm;
use App\Models\Deadline;
use App\Models\Matter;
use App\Support\JudicialCalendar;
use Illuminate\Support\Carbon;
use Livewire\Attributes\Computed;
use Livewire\Component;

new class extends Component
{
    public Matter $matter;

    public DeadlineForm $form;

    public function mount(Matter $matter): void
    {
        $this->matter = $matter->load(['client', 'lawyer']);
    }

    public function render()
    {
        return $this->view()->title("{$this->matter->reference} · {$this->matter->title}");
    }

    #[Computed]
    public function calendar(): JudicialCalendar
    {
        return JudicialCalendar::fromDatabase();
    }

    #[Computed]
    public function deadlines()
    {
        return $this->matter->deadlines()->get();
    }

    #[Computed]
    public function closedDays(): array
    {
        return $this->calendar->closedDaysBetween(today()->subMonths(3), today(), $this->form->urgent);
    }

    #[Computed]
    public function preview(): ?array
    {
        if (! $this->form->notified_on || ! $this->form->days || $this->form->days < 1) {
            return null;
        }

        $notifiedOn = Carbon::parse($this->form->notified_on);
        $dueOn = $this->calendar->dueDate($notifiedOn, (int) $this->form->days, $this->form->urgent);

        $skipped = collect($this->calendar->closedDaysBetween($notifiedOn->copy()->addDay(), $dueOn, $this->form->urgent))
            ->reject(fn (string $reason) => in_array($reason, ['Sábado', 'Domingo'], true))
            ->unique()
            ->values();

        return [
            'due' => $dueOn,
            'filing' => $this->calendar->filingDeadline($dueOn, $this->form->urgent),
            'skipped' => $skipped,
        ];
    }

    public function updated(string $property): void
    {
        if ($property === 'form.preset') {
            $this->form->applyPreset();
        }
    }

    public function save(): void
    {
        $deadline = $this->form->store($this->matter, $this->calendar);

        $this->notify("Plazo guardado. Vence el {$deadline->due_on->isoFormat('dddd D [de] MMMM')}.");
    }

    public function complete(int $deadlineId): void
    {
        $deadline = $this->matter->deadlines()->findOrFail($deadlineId);
        $deadline->update(['completed_at' => now()]);

        $this->notify("{$deadline->action}, presentado.");
    }
};
?>
```

El método `updated()` se ejecuta cuando cambia cualquier propiedad, y si es el plazo habitual rellena el trámite y los días. La propiedad `closedDays` le pasa al calendario los días inhábiles de los últimos tres meses. La de `preview` devuelve el vencimiento que saldría con lo escrito en el formulario, el último momento para presentar el escrito y los días inhábiles que se ha saltado por el camino, sin contar los fines de semana.

La vista enseña arriba los datos del expediente y de su cliente, que puedes copiar del [repositorio](https://github.com/neoguias/tutorial-software-despachos-laravel/tree/main/resources/views/pages). La parte que importa es la lista de plazos, con el vencimiento, el último momento para presentar el escrito y el estado de cada uno en su color:

```blade
<h2 class="mt-8 mb-3 text-lg font-semibold">Plazos</h2>
<ul class="divide-y divide-slate-100 rounded-lg border border-slate-200 bg-white">
    @forelse ($this->deadlines as $deadline)
        @php($state = $deadline->state($this->calendar))
        <li wire:key="deadline-{{ $deadline->id }}" class="flex flex-wrap items-center gap-3 px-4 py-3 text-sm">
            <div class="mr-auto min-w-0">
                <div class="font-medium">{{ $deadline->action }}</div>
                <div class="text-xs text-slate-500">
                    Notificado el {{ $deadline->notified_on->isoFormat('D [de] MMMM') }} · {{ $deadline->days }} días hábiles{{ $deadline->urgent ? ', urgente' : '' }}
                </div>
            </div>
            <div class="text-right">
                <div>Vence el {{ $deadline->due_on->isoFormat('ddd D [de] MMMM') }}</div>
                <div class="text-xs text-slate-500">Hasta el {{ $deadline->filingDeadline($this->calendar)->isoFormat('ddd D [a las] HH:mm') }}</div>
            </div>
            <span @class([
                'w-28 rounded-full px-2 py-0.5 text-center text-xs font-medium',
                'bg-red-100 text-red-800' => in_array($state, [DeadlineState::DueToday, DeadlineState::GraceDay, DeadlineState::Missed]),
                'bg-amber-100 text-amber-800' => $state === DeadlineState::Soon,
                'bg-slate-100 text-slate-600' => $state === DeadlineState::Pending,
                'bg-emerald-50 text-emerald-700' => $state === DeadlineState::Done,
            ])>{{ $state->label() }}</span>
            @if (! $deadline->completed_at)
                <button wire:click="complete({{ $deadline->id }})" class="rounded border border-slate-300 px-2 py-1 text-xs hover:bg-slate-50">Presentado</button>
            @endif
        </li>
    @empty
        <li class="px-4 py-3 text-sm text-slate-500">Este expediente todavía no tiene plazos.</li>
    @endforelse
</ul>
```

Y el formulario del nuevo plazo cierra la ficha:

```blade
<form wire:submit="save" class="h-fit rounded-lg border border-slate-200 bg-white p-4">
    <h2 class="mb-3 text-lg font-semibold">Nuevo plazo</h2>
    <label class="block text-sm">Plazo habitual
        <select wire:model.live="form.preset" class="mt-1 w-full rounded border border-slate-300 px-2 py-1.5">
            <option value="">Otro</option>
            @foreach (config('firm.presets') as $index => $preset)
                <option value="{{ $index }}">{{ $preset['action'] }} ({{ $preset['days'] }} días, art. {{ $preset['article'] }})</option>
            @endforeach
        </select>
    </label>

    <label class="mt-3 block text-sm">Trámite
        <input wire:model="form.action" class="mt-1 w-full rounded border border-slate-300 px-2 py-1.5">
        @error('form.action') <span class="text-xs text-red-600">{{ $message }}</span> @enderror
    </label>

    <div class="mt-3 grid grid-cols-2 gap-3">
        <label class="block text-sm">Notificado el
            <x-wirepicker id="notified-on" wire:model.live="form.notified_on" :max="today()->toDateString()"
                :disabled-dates="$this->closedDays" allow-unavailable
                trigger-class="mt-1 rounded border border-slate-300 px-2 py-1.5 text-sm" />
            @error('form.notified_on') <span class="text-xs text-red-600">{{ $message }}</span> @enderror
        </label>
        <label class="block text-sm">Días hábiles
            <input type="number" min="1" wire:model.live.debounce.300ms="form.days" class="mt-1 w-full rounded border border-slate-300 px-2 py-1.5">
            @error('form.days') <span class="text-xs text-red-600">{{ $message }}</span> @enderror
        </label>
    </div>

    <label class="mt-3 flex items-center gap-2 text-sm">
        <input type="checkbox" wire:model.live="form.urgent" class="rounded border-slate-300">
        Actuación urgente (agosto y Navidad cuentan)
    </label>

    @if ($this->preview)
        <div class="mt-4 rounded bg-indigo-50 p-3 text-sm text-indigo-900">
            <p>Vence el <strong>{{ $this->preview['due']->isoFormat('dddd D [de] MMMM [de] YYYY') }}</strong>.</p>
            <p class="text-xs">Se puede presentar hasta el {{ $this->preview['filing']->isoFormat('dddd D [de] MMMM [a las] HH:mm') }}.</p>
            @if ($this->preview['skipped']->isNotEmpty())
                <p class="mt-2 text-xs">Además de los fines de semana, no cuentan:</p>
                <ul class="mt-1 flex flex-wrap gap-1">
                    @foreach ($this->preview['skipped'] as $reason)
                        <li class="rounded bg-white px-1.5 py-0.5 text-xs">{{ $reason }}</li>
                    @endforeach
                </ul>
            @endif
        </div>
    @endif

    <button class="mt-4 w-full rounded bg-indigo-700 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-800">Guardar plazo</button>
</form>
```

En el selector de fecha, `disabled-dates` recibe los días inhábiles con su motivo, y `allow-unavailable` hace que se vean rayados pero se puedan elegir, porque una notificación puede llegar en sábado o en agosto. El calendario queda así, con el festivo del 2 de noviembre y los fines de semana rayados.

![Selector de la fecha de notificación con los días inhábiles rayados](/images/posts/crear-software-despachos-abogados-laravel/calendario-notificacion.webp)

Al elegir la fecha, el formulario enseña el vencimiento y los días que no ha contado. Un recurso de apelación notificado el 27 de noviembre vence el 12 de enero, porque se salta el puente de diciembre y toda la Navidad.

![Cálculo del vencimiento de un plazo antes de guardarlo, con los días inhábiles que no cuentan](/images/posts/crear-software-despachos-abogados-laravel/vencimiento.webp)

### Crea la pantalla de clientes

La pantalla de clientes sigue el mismo esquema que la de expedientes, con un formulario en `app/Livewire/Forms/ClientForm.php`, una tabla y una ventana de alta. Su clase cuenta los expedientes abiertos de cada cliente con `withCount()`:

```php
#[Computed]
public function clients()
{
    return Client::query()
        ->withCount(['matters' => fn ($query) => $query->where('status', 'open')])
        ->searchText($this->search)
        ->orderBy('name')
        ->get();
}
```

El resto de la clase, la vista y el formulario son como los de expedientes, y los puedes copiar del [repositorio](https://github.com/neoguias/tutorial-software-despachos-laravel/tree/main/resources/views/pages).

### Crea la pantalla de festivos

Los festivos locales cambian cada año, así que el despacho necesita una pantalla para añadirlos. Cada vez que se añade o se quita uno, la pantalla vuelve a calcular los plazos abiertos y dice cuántos han cambiado de fecha. El componente va en `resources/views/pages/⚡holidays.blade.php` y lo puedes copiar entero del [repositorio](https://github.com/neoguias/tutorial-software-despachos-laravel/tree/main/resources/views/pages). Lo que importa son sus métodos para guardar y quitar un festivo:

```php
public function save(): void
{
    $data = $this->validate([
        'date' => ['required', 'date', Rule::unique('holidays', 'date')],
        'name' => ['required', 'string', 'max:120'],
        'scope' => ['required', Rule::enum(HolidayScope::class)],
    ]);

    Holiday::create($data);
    $this->reset('date', 'name');

    $this->afterChange('Festivo añadido.');
}

public function delete(int $holidayId): void
{
    Holiday::findOrFail($holidayId)->delete();

    $this->afterChange('Festivo quitado.');
}

private function afterChange(string $message): void
{
    $moved = Deadline::recalculatePending();

    $this->notify(match ($moved) {
        0 => "{$message} Ningún plazo cambia de fecha.",
        1 => "{$message} Un plazo cambia de fecha.",
        default => "{$message} {$moved} plazos cambian de fecha.",
    });
}
```

Los festivos nacionales y autonómicos ya los carga el seeder, así que en esta pantalla se añaden sobre todo los locales, cada año cuando los publica el boletín de la comunidad. La vista enseña la lista del año elegido con el ámbito de cada festivo y, al lado, el formulario para añadir uno.

![Pantalla de festivos con los nacionales, los de Andalucía y los locales de Sevilla](/images/posts/crear-software-despachos-abogados-laravel/festivos.webp)

## El aviso de cada mañana

La agenda solo sirve si alguien la abre. Para que ningún plazo dependa de eso, cada mañana de lunes a viernes la aplicación enviará a cada abogado un correo con sus plazos que vencen en los próximos tres días hábiles, los que vencen ese día y los que están en el día de gracia.

### Crea la notificación

Crea la notificación con Artisan:

```bash
php artisan make:notification DeadlinesDue
```

Edita el archivo `app/Notifications/DeadlinesDue.php`. Cada plazo es una línea del correo, redactada según su situación:

```php
<?php

namespace App\Notifications;

use App\Enums\DeadlineState;
use App\Models\Deadline;
use App\Support\JudicialCalendar;
use Illuminate\Notifications\Messages\MailMessage;
use Illuminate\Notifications\Notification;
use Illuminate\Support\Collection;

class DeadlinesDue extends Notification
{
    public function __construct(public Collection $deadlines, public JudicialCalendar $calendar) {}

    public function via(object $notifiable): array
    {
        return ['mail'];
    }

    public function toMail(object $notifiable): MailMessage
    {
        $count = $this->deadlines->count();

        $message = (new MailMessage)
            ->subject($count > 1 ? "Tienes {$count} plazos a punto de vencer" : 'Tienes un plazo a punto de vencer')
            ->greeting("Buenos días, {$notifiable->name}:");

        foreach ($this->deadlines as $deadline) {
            $dueOn = $deadline->due_on->isoFormat('dddd D [de] MMMM');
            $filing = $deadline->filingDeadline($this->calendar)->isoFormat('dddd D [a las] HH:mm');

            $when = match ($deadline->state($this->calendar)) {
                DeadlineState::GraceDay => "Venció el {$dueOn}. Aún se puede presentar hasta el {$filing}.",
                DeadlineState::DueToday => "Vence hoy. Se puede presentar hasta el {$filing}.",
                default => "Vence el {$dueOn}.",
            };

            $message->line("**{$deadline->matter->reference}** · {$deadline->action} ({$deadline->matter->client->name}). {$when}");
        }

        return $message
            ->action('Abrir la agenda', route('agenda', ['lawyer' => $notifiable->id]))
            ->salutation("Un saludo,\n\n".config('firm.name'));
    }
}
```

### Crea el comando

El comando reúne los plazos que hay que avisar y manda un correo a cada abogado con los suyos. Créalo con Artisan:

```bash
php artisan make:command RemindDeadlines
```

Edita el archivo `app/Console/Commands/RemindDeadlines.php`:

```php
<?php

namespace App\Console\Commands;

use App\Enums\DeadlineState;
use App\Models\Deadline;
use App\Notifications\DeadlinesDue;
use App\Support\JudicialCalendar;
use Illuminate\Console\Command;

class RemindDeadlines extends Command
{
    protected $signature = 'deadlines:remind';

    protected $description = 'Avisa por email a cada abogado de sus plazos a punto de vencer';

    public function handle(): int
    {
        $calendar = JudicialCalendar::fromDatabase();
        $urgentStates = [DeadlineState::Soon, DeadlineState::DueToday, DeadlineState::GraceDay];

        $byLawyer = Deadline::pending()
            ->with(['matter.client', 'matter.lawyer'])
            ->orderBy('due_on')
            ->get()
            ->filter(fn (Deadline $deadline) => in_array($deadline->state($calendar), $urgentStates, true))
            ->groupBy(fn (Deadline $deadline) => $deadline->matter->user_id);

        foreach ($byLawyer as $deadlines) {
            $deadlines->first()->matter->lawyer->notify(new DeadlinesDue($deadlines, $calendar));
        }

        $this->info("Avisos enviados: {$byLawyer->count()}.");

        return self::SUCCESS;
    }
}
```

Los plazos que hay que avisar son los abiertos que están en sus últimos días hábiles, los que vencen hoy y los que siguen en el día de gracia. Se agrupan por el abogado responsable del expediente, así que cada uno recibe un solo correo con todos los suyos.

### Programa el comando

En `routes/console.php`, programa el comando de lunes a viernes a las 8:00:

```php
<?php

use Illuminate\Support\Facades\Schedule;

Schedule::command('deadlines:remind')->weekdays()->at('08:00');
```

En el servidor necesitarás la tarea de cron que ejecuta `php artisan schedule:run` cada minuto, como en cualquier aplicación de Laravel. Para probarlo sin esperar, ejecuta el comando a mano:

```bash
php artisan deadlines:remind
```

Con los datos de ejemplo, la consola responde con `Avisos enviados: 1.` y, como en local el correo está configurado con `MAIL_MAILER=log`, el mensaje aparece en `storage/logs/laravel.log`. El de Javier Ortega tiene este aspecto.

![Correo diario con los plazos a punto de vencer de un abogado](/images/posts/crear-software-despachos-abogados-laravel/correo.webp)

## Tests

En una aplicación que calcula plazos, los tests importantes son los del cómputo. Los haremos con fechas reales de 2026 y los festivos de Sevilla, comprobando cada regla por separado. Crea `tests/Feature/JudicialCalendarTest.php`, que empieza así:

```php
class JudicialCalendarTest extends TestCase
{
    private function calendar(): JudicialCalendar
    {
        return new JudicialCalendar([
            '2026-08-15' => 'Asunción de la Virgen',
            '2026-12-07' => 'Lunes siguiente al Día de la Constitución Española',
            '2026-12-08' => 'Inmaculada Concepción',
            '2026-12-25' => 'Natividad del Señor',
            '2027-01-01' => 'Año Nuevo',
            '2027-01-06' => 'Epifanía del Señor',
        ]);
    }

    private function date(string $date): CarbonImmutable
    {
        return CarbonImmutable::parse($date);
    }

    public function test_it_starts_counting_the_day_after_the_notification_and_skips_the_weekend(): void
    {
        $this->assertSame('2026-12-04', $this->calendar()->dueDate($this->date('2026-11-27'), 5)->toDateString());
    }

    public function test_it_skips_holidays(): void
    {
        $this->assertSame('2026-12-14', $this->calendar()->dueDate($this->date('2026-12-03'), 5)->toDateString());
        $this->assertSame('2026-12-10', (new JudicialCalendar)->dueDate($this->date('2026-12-03'), 5)->toDateString());
    }

    public function test_it_skips_from_christmas_eve_to_epiphany(): void
    {
        $this->assertSame('2027-01-08', $this->calendar()->dueDate($this->date('2026-12-18'), 5)->toDateString());
    }
```

El primer test es el recurso notificado el viernes 27 de noviembre, que se cuenta de lunes a viernes y vence el 4 de diciembre. El segundo comprueba que los festivos del 7 y el 8 de diciembre alargan dos días un plazo notificado el día 3, comparándolo con un calendario sin festivos.

El resto del archivo comprueba las actuaciones urgentes, la notificación en sábado, el día de gracia y los estados de un plazo. El de los estados recorre un mismo plazo en distintos momentos:

```php
public function test_a_deadline_knows_how_it_stands(): void
{
    $calendar = $this->calendar();
    $deadline = new Deadline(['notified_on' => '2026-11-27', 'days' => 5, 'urgent' => false, 'due_on' => '2026-12-04']);

    $this->assertSame(DeadlineState::Pending, $deadline->state($calendar, $this->date('2026-11-27 10:00')));
    $this->assertSame(DeadlineState::Soon, $deadline->state($calendar, $this->date('2026-12-01 10:00')));
    $this->assertSame(DeadlineState::DueToday, $deadline->state($calendar, $this->date('2026-12-04 18:00')));
    $this->assertSame(DeadlineState::GraceDay, $deadline->state($calendar, $this->date('2026-12-05 11:00')));
    $this->assertSame(DeadlineState::GraceDay, $deadline->state($calendar, $this->date('2026-12-09 14:59')));
    $this->assertSame(DeadlineState::Missed, $deadline->state($calendar, $this->date('2026-12-09 15:00')));

    $deadline->completed_at = $this->date('2026-12-02 12:00');
    $this->assertSame(DeadlineState::Done, $deadline->state($calendar, $this->date('2026-12-09 16:00')));
}
```

El plazo vence el viernes 4, y como el lunes 7 y el martes 8 son festivos, sigue en el día de gracia hasta el miércoles 9 a las 15:00. Un minuto antes todavía se puede presentar, y a esa hora ya se ha perdido.

En `tests/Feature/LawFirmTest.php` van los tests de las pantallas y del correo. Fijan el día con `travelTo()` para que no dependan de cuándo se ejecuten, y cargan los festivos reales. Este comprueba que añadir un festivo local mueve los plazos abiertos y no los presentados:

```php
public function test_a_new_local_holiday_moves_the_open_deadlines_that_cross_it(): void
{
    $matter = $this->matter();
    $open = $matter->deadlines()->create(['action' => 'Recurso de reposición', 'notified_on' => '2026-11-27', 'days' => 5, 'due_on' => '2026-12-04']);
    $done = $matter->deadlines()->create(['action' => 'Recurso de reposición', 'notified_on' => '2026-11-27', 'days' => 5, 'due_on' => '2026-12-04', 'completed_at' => now()]);

    Livewire::test('pages::holidays')
        ->set('date', '2026-12-02')
        ->set('name', 'Fiesta local de prueba')
        ->set('scope', 'local')
        ->call('save')
        ->assertHasNoErrors();

    $this->assertSame('2026-12-09', $open->fresh()->due_on->toDateString());
    $this->assertSame('2026-12-04', $done->fresh()->due_on->toDateString());
}
```

Puedes copiar el resto de los tests del repositorio. Ejecútalos todos con este comando:

```bash
php artisan test
```

Deberían pasar los 17:

```text
Tests:    17 passed (45 assertions)
```

## Finalizando

Con esto ya tienes una aplicación que lleva los expedientes de un despacho, calcula los plazos procesales con las reglas de la LEC y avisa cada mañana de lo que está a punto de vencer. Para usarla en un despacho de verdad te faltarían algunas piezas:

- **Usuarios y permisos**: un acceso para cada abogado, de modo que cada uno vea por defecto su agenda. Si el despacho tiene varias sedes, un paquete de roles como [Larallow](https://edulazaro.com/portfolio/larallow) limita qué ve cada una.
- **Otras jurisdicciones**: lo laboral, lo penal y lo contencioso tienen sus propias reglas de días hábiles, así que el calendario debería recibir la jurisdicción del expediente.
- **Plazos por meses y notificaciones electrónicas**: los plazos por meses se cuentan de fecha a fecha, y las notificaciones que nadie abre se dan por hechas al tercer día. Ambos casos caben en `JudicialCalendar` como métodos nuevos.
- **Festivos de cada partido judicial**: aquí todos los expedientes usan los festivos de Sevilla. Un despacho que litiga en varias ciudades necesita los festivos locales de cada juzgado.

::: if-published post="generar-contratos-plantillas-laravel"
La serie sigue con la generación de documentos, como la hoja de encargo o un requerimiento de pago, a partir de plantillas de Word con los datos del expediente, en [este otro tutorial](/generar-contratos-plantillas-laravel/).
:::

Si lo que necesitas es el software de gestión de un despacho real, con varias sedes, portal del cliente o integración con otros sistemas, en Kenodo desarrollamos [software de gestión para despachos](https://kenodo.com/es/industrias/legal/gestion-de-despachos).

Recuerda que siempre puedes consultar el [código completo de la aplicación en GitHub](https://github.com/neoguias/tutorial-software-despachos-laravel).

Esto ha sido todo. Espero que este tutorial te haya resultado útil.
