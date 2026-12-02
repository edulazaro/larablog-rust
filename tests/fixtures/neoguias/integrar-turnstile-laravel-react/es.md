---
title: "Cómo integrar Turnstile en Laravel con React"
slug: integrar-turnstile-laravel-react
description: "Integra Cloudflare Turnstile en Laravel con React usando Laracaptcha: formulario, validación del token, errores y pruebas."
date: 2026-12-03
category: react
tags: [laravel]
author: neeonez
draft: false
---

En este tutorial vamos a ver cómo integrar **Cloudflare Turnstile con Laravel y React**. Crearemos un formulario de contacto con campos controlados, enviaremos la consulta mediante `fetch` y validaremos el token del captcha antes de mandar el correo.

React se montará dentro de una vista Blade usando Vite. El ejemplo puede convivir con otras páginas de Laravel y no necesita un adaptador de navegación para resolver este formulario.

## Introducción

Antes de continuar, te vendrá bien tener a mano estas guías:

- **PHP**: [Tutorial de PHP](/php/).
- **HTML**: [Tutorial de HTML](/html/).
- **React**: [Guía para trabajar con React](/tutorial-react/).
- **Node.js**: [Cómo instalar Node.js](/instalar-node-ubuntu/).
- **Consola**: [Introducción a la línea de comandos](/linea-de-comandos/).

Necesitarás PHP 8.3 o posterior y [Composer](https://getcomposer.org/). Para compilar la interfaz utilizaremos Node.js 24 y npm. El formulario terminado tendrá este aspecto:

![Formulario de contacto con Laravel, React y Turnstile](/images/posts/integrar-turnstile-laravel-react/formulario.webp)

## Instala las dependencias

Utilizaremos [Laracaptcha](https://github.com/edulazaro/laracaptcha) para disponer del componente de React y de la regla de PHP. El primero entrega el token mediante `onToken`; la segunda lo verifica al recibir la petición.

En un proyecto de Laravel 13 necesitaremos React, React DOM y el plugin de Vite para compilar JSX. Añade las dependencias de este modo:

```bash
composer create-project laravel/laravel:^13.0 contacto-turnstile-react
cd contacto-turnstile-react
composer require edulazaro/laracaptcha:^1.2
npm install react@^19.3 react-dom@^19.3
npm install -D @vitejs/plugin-react@^6.1
```

## Configura Turnstile

Cloudflare ofrece [claves específicas para desarrollo](https://developers.cloudflare.com/turnstile/troubleshooting/testing/). Vamos a utilizarlas para verificar la conexión entre React y Laravel antes de crear el widget del dominio definitivo. La selección del proveedor se guarda en `.env`:

```dotenv
CAPTCHA_DRIVER=turnstile
TURNSTILE_KEY=1x00000000000000000000AA
TURNSTILE_SECRET=1x0000000000000000000000000000000AA

CACHE_STORE=file
SESSION_DRIVER=file
MAIL_MAILER=log
MAIL_FROM_ADDRESS=web@example.com
MAIL_FROM_NAME="Mi aplicación"
CONTACT_RECIPIENT=contacto@example.com
```

Usaremos archivos para la sesión y la caché, de manera que este ejemplo no necesita tablas propias. Si tenías la configuración cacheada, actualízala con `php artisan config:clear`.

## Prepara el correo de contacto

Cuando el visitante supere las validaciones, Laravel construirá un correo con los datos de la consulta. El destinatario será una opción de configuración del servidor. En local usaremos el log, así podremos comprobar el envío sin introducir credenciales SMTP en el ejemplo.

Para disponer de una plantilla separada, crea el correo con este comando:

```bash
php artisan make:mail ContactMessage --view=mail.contact
```

Los valores que acepte Laravel llegarán a `app/Mail/ContactMessage.php`. Esta clase prepara un asunto fijo y conserva el email del visitante como dirección de respuesta:

```php
<?php

namespace App\Mail;

use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Address;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;

class ContactMessage extends Mailable
{
    public function __construct(
        public string $senderName,
        public string $senderEmail,
        public string $messageBody,
    ) {}

    public function envelope(): Envelope
    {
        return new Envelope(
            subject: 'Consulta desde la web',
            replyTo: [new Address($this->senderEmail, $this->senderName)],
        );
    }

    public function content(): Content
    {
        return new Content(text: 'mail.contact');
    }
}
```

Nos falta dar contenido a `resources/views/mail/contact.blade.php`; utilizaremos una vista de texto como esta:

```blade
Nombre: {{ $senderName }}
Email: {{ $senderEmail }}

{{ $messageBody }}
```

El buzón de destino se configura en `config/contact.php`. Con esta opción tendremos un único punto donde decidirlo:

```php
<?php

return ['recipient' => env('CONTACT_RECIPIENT', 'contacto@example.com')];
```

Utilizamos la dirección de respuesta para el email introducido. Así el transporte podrá enviar desde la cuenta que pertenece a nuestra aplicación.

## Valida el formulario en Laravel

El controlador enviará a la vista las props que necesita Turnstile y atenderá la petición JSON del formulario. La validación del campo `captcha` debe ocurrir antes de ejecutar la operación final. Genera la clase y prepara sus dos métodos:

```bash
php artisan make:controller ContactController
```

```php
<?php

namespace App\Http\Controllers;

use App\Mail\ContactMessage;
use EduLazaro\Laracaptcha\Facades\Captcha;
use EduLazaro\Laracaptcha\Rules\Captcha as CaptchaRule;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Mail;
use Illuminate\View\View;

class ContactController extends Controller
{
    public function create(): View
    {
        return view('contact', ['captcha' => Captcha::props()]);
    }

    public function store(Request $request): JsonResponse
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:100'],
            'email' => ['required', 'email', 'max:254'],
            'message' => ['required', 'string', 'min:10', 'max:3000'],
            'captcha' => ['required', new CaptchaRule],
        ]);

        Mail::to(config('contact.recipient'))->send(new ContactMessage(
            $data['name'], $data['email'], $data['message'],
        ));

        return response()->json(['message' => 'Hemos recibido tu mensaje.']);
    }
}
```

## Define las rutas

React recibirá la dirección de envío generada por Laravel. Para ello registraremos una ruta con nombre para cada método HTTP en `routes/web.php`. El POST tendrá un límite de cinco solicitudes por minuto:

```php
<?php

use App\Http\Controllers\ContactController;
use Illuminate\Support\Facades\Route;

Route::get('/contacto', [ContactController::class, 'create'])->name('contact.create');
Route::post('/contacto', [ContactController::class, 'store'])
    ->middleware('throttle:5,1')->name('contact.send');
```

## Configura Vite para React

Para compilar el JSX vamos a registrar el plugin de React. También indicaremos la ruta del componente del captcha dentro de `vite.config.js`:

```js
import { defineConfig } from 'vite';
import laravel from 'laravel-vite-plugin';
import react from '@vitejs/plugin-react';

export default defineConfig({
    plugins: [
        laravel({ input: ['resources/js/app.jsx'], refresh: true }),
        react(),
    ],
    resolve: {
        alias: {
            '@laracaptcha': new URL('./vendor/edulazaro/laracaptcha/resources/js', import.meta.url).pathname,
        },
    },
});
```

El componente se encuentra dentro de la instalación de Composer. Por eso `@laracaptcha` es un alias de Vite y no otra dependencia que debamos buscar en npm.

## Monta el formulario en la vista

Vamos a preparar `resources/views/contact.blade.php` para cargar React. La página incluirá el token CSRF y los datos que recibirá el componente al montarse:

```blade
<!doctype html>
<html lang="es">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Formulario de contacto</title>
    <link rel="stylesheet" href="{{ asset('contacto.css') }}">
    <meta name="csrf-token" content="{{ csrf_token() }}">
    @viteReactRefresh
    @vite('resources/js/app.jsx')
</head>
<body>
<div id="contact-app"
    data-captcha="{{ json_encode($captcha) }}"
    data-endpoint="{{ route('contact.send') }}"></div>
</body>
</html>
```

El arranque de React irá en `resources/js/app.jsx`, donde crearemos la raíz y sus props:

```jsx
import { createRoot } from 'react-dom/client';
import ContactForm from './ContactForm.jsx';

const element = document.getElementById('contact-app');

createRoot(element).render(
    <ContactForm captcha={JSON.parse(element.dataset.captcha)} endpoint={element.dataset.endpoint} />
);
```

## Construye el formulario con React

En `resources/js/ContactForm.jsx` crearemos el formulario como componente de React. Utilizaremos `useState` para los datos y `useRef` para acceder al reinicio del widget. El callback de Turnstile actualizará exclusivamente el campo del token:

```jsx
import { useRef, useState } from 'react';
import { Captcha } from '@laracaptcha/react';

export default function ContactForm({ captcha, endpoint }) {
    const [form, setForm] = useState({ name: '', email: '', message: '', captcha: '' });
    const [errors, setErrors] = useState({});
    const [notice, setNotice] = useState('');
    const [busy, setBusy] = useState(false);
    const captchaWidget = useRef(null);

    function update(field, value) {
        setForm((current) => ({ ...current, [field]: value }));
    }

    async function submit(event) {
        event.preventDefault();
        setBusy(true);
        setErrors({});
        setNotice('');

        try {
            const response = await fetch(endpoint, {
                method: 'POST',
                headers: {
                    Accept: 'application/json',
                    'Content-Type': 'application/json',
                    'X-CSRF-TOKEN': document.querySelector('meta[name="csrf-token"]').content,
                },
                body: JSON.stringify(form),
            });
            const result = await response.json();

            if (!response.ok) {
                setErrors(result.errors ?? { form: ['El envío ha fallado. Espera unos segundos y vuelve a intentarlo.'] });
                return;
            }

            setNotice(result.message);
            setForm({ name: '', email: '', message: '', captcha: '' });
        } catch {
            setErrors({ form: ['No se pudo completar la petición. Comprueba tu conexión antes de volver a intentarlo.'] });
        } finally {
            setBusy(false);
            captchaWidget.current?.reset();
            update('captcha', '');
        }
    }

    return (
        <main>
            <p className="eyebrow">Turnstile · Laravel + React</p>
            <h1>Escríbenos</h1>
            <p>Envíanos tu consulta desde este formulario.</p>
            {notice && <p className="success" role="status">{notice}</p>}
            {errors.form && <p className="error" role="alert">{errors.form[0]}</p>}

            <form onSubmit={submit}>
                <label htmlFor="name">Nombre</label>
                <input id="name" value={form.name} onChange={(e) => update('name', e.target.value)} required maxLength={100} autoComplete="name" />
                {errors.name && <p className="error">{errors.name[0]}</p>}

                <label htmlFor="email">Email</label>
                <input id="email" type="email" value={form.email} onChange={(e) => update('email', e.target.value)} required maxLength={254} autoComplete="email" />
                {errors.email && <p className="error">{errors.email[0]}</p>}

                <label htmlFor="message">Mensaje</label>
                <textarea id="message" value={form.message} onChange={(e) => update('message', e.target.value)} required minLength={10} maxLength={3000} />
                {errors.message && <p className="error">{errors.message[0]}</p>}

                <div className="captcha">
                    <Captcha {...captcha} ref={captchaWidget} language="es"
                        onToken={(token) => update('captcha', token)}
                        onError={() => setErrors({ captcha: ['No se ha cargado el captcha. Recarga la página.'] })} />
                    {errors.captcha && <p className="error">{errors.captcha[0]}</p>}
                </div>
                <button disabled={busy || !form.captcha}>{busy ? 'Enviando…' : 'Enviar mensaje'}</button>
            </form>
        </main>
    );
}
```

La actualización `setForm((current) => ...)` utiliza el estado más reciente. Esto importa en `onToken`, porque el widget puede responder después de que el usuario haya comenzado a escribir. Así evitamos sobrescribir esos cambios con una copia antigua del formulario.

El botón permanece desactivado mientras falta el captcha o se procesa la consulta. En el servidor seguimos exigiendo el token aunque alguien modifique ese botón. Finalmente pedimos al widget una respuesta nueva para que el siguiente envío no dependa de un token utilizado.

## Añade los estilos

Para mantener el ejemplo fácil de incorporar, el CSS se servirá desde el directorio público. Guarda en `public/contacto.css` estas reglas y modifica sus colores cuando lo adaptes a tu aplicación:

```css
* { box-sizing: border-box; }
body { margin: 0; background: #f2f5f9; color: #172033; font: 16px/1.5 system-ui, sans-serif; }
main { width: min(560px, calc(100% - 32px)); margin: 40px auto; padding: 24px; background: white; border: 1px solid #dce3ed; border-radius: 16px; }
h1 { margin: 4px 0 12px; font-size: 28px; }
.eyebrow { color: #4255b5; font-weight: 700; font-size: 14px; }
label { display: block; margin: 16px 0 5px; font-weight: 600; }
input, textarea { width: 100%; padding: 10px; border: 1px solid #aab6c7; border-radius: 6px; font: inherit; }
textarea { min-height: 100px; resize: vertical; }
.captcha { margin: 20px 0; }
button { width: 100%; padding: 12px; color: white; background: #344caa; border: 0; border-radius: 7px; font: inherit; cursor: pointer; }
button:disabled { opacity: .6; cursor: wait; }
.error { color: #a31521; }
.success { padding: 10px; background: #e5f5eb; color: #195e35; }
@media (max-width: 420px) { main { width: calc(100% - 16px); padding: 12px; margin: 16px auto; } }
```

## Prueba el formulario

Construye los assets y entra en `/contacto`. Al enviar verás la confirmación dentro del componente, sin una navegación completa. Revisa también la consola del navegador y el log de Laravel para comprobar que el mensaje se ha procesado.

Estos comandos compilan la interfaz y arrancan Laravel:

```bash
npm run build
php artisan serve
```

Los mensajes de desarrollo se pueden consultar aquí:

```bash
tail -f storage/logs/laravel.log
```

## Prepara Turnstile para producción

Con las claves definitivas puedes vincular el desafío a una acción concreta. Aquí emplearemos `contact`: React la recibirá junto a las opciones públicas y Laravel comprobará que el token pertenece a ese envío.

La llamada que prepara las props desde el controlador sería:

```php
Captcha::props(action: 'contact')
```

El campo del token debe utilizar entonces esta regla:

```php
CaptchaRule::make(action: 'contact')
```

Este cambio se aplica con las credenciales registradas para tu sitio. El widget de pruebas no proporciona una acción personalizada verificable de la misma manera.

## Revisa la configuración del servidor

El paso a producción requiere las claves del sitio, un certificado HTTPS y un transporte de correo operativo. Podemos reforzar la comprobación indicando los dominios autorizados:

```dotenv
CAPTCHA_HOSTNAMES=ejemplo.com,www.ejemplo.com
```

Utiliza tu dominio en esa variable cuando trabajes con el widget real. La [validación de Cloudflare](https://developers.cloudflare.com/turnstile/get-started/server-side-validation/) impide reutilizar una respuesta y establece una duración de cinco minutos. Las credenciales privadas seguirán fuera de React.

Recuerda cambiar `MAIL_MAILER` y configurar el proveedor que realmente enviará las consultas. Puedes usar una cola para el correo, conservando la validación del token antes de despacharlo.

## Comprueba la validación con tests

En los tests del servidor podemos sustituir la consulta a Cloudflare por `Captcha::fake()`. El caso contrario se prepara con `Captcha::fake(false)`. La prueba comprobará que el controlador solo envía el correo después de aceptar la verificación.

Genera un test que cubrirá el controlador del formulario:

```bash
php artisan make:test ContactFormTest --phpunit
```

Importa estas clases al comienzo del archivo y añade el siguiente método a tu prueba:

```php
use App\Mail\ContactMessage;
use EduLazaro\Laracaptcha\Facades\Captcha;
use Illuminate\Support\Facades\Mail;

public function test_contact_form_sends_a_verified_message(): void
{
    Captcha::fake();
    Mail::fake();

    $this->postJson('/contacto', [
        'name' => 'Edu',
        'email' => 'edu@example.com',
        'message' => 'Una consulta de prueba para el formulario.',
        'captcha' => 'test-token',
    ])->assertOk();

    Mail::assertSent(ContactMessage::class);
}
```

Lanza `php artisan test --filter=ContactFormTest` para verificarlo. Después amplía el test con un captcha ausente, una comprobación fallida y el intento de repetir el token.

## Finalizando

Hemos conectado un formulario React con Turnstile y una validación real en Laravel. Puedes trasladar el estado a tus hooks habituales o adaptar el envío a Inertia si tu aplicación ya lo utiliza. Mantén la renovación del token y la comprobación en PHP al cambiar esas piezas.

- ::: if-published post="integrar-turnstile-laravel"
  **Turnstile con Blade**: [Cómo integrar Turnstile en Laravel](/integrar-turnstile-laravel/).
  :::

- ::: if-published post="integrar-turnstile-laravel-livewire"
  **Turnstile con Livewire**: [Cómo integrar Turnstile en Laravel con Livewire](/integrar-turnstile-laravel-livewire/).
  :::

- ::: if-published post="integrar-turnstile-laravel-vue"
  **Turnstile con Vue**: [Cómo integrar Turnstile en Laravel con Vue](/integrar-turnstile-laravel-vue/).
  :::

- ::: if-published post="integrar-turnstile-laravel-svelte"
  **Turnstile con Svelte**: [Cómo integrar Turnstile en Laravel con Svelte](/integrar-turnstile-laravel-svelte/).
  :::

- ::: if-published post="integrar-recaptcha-laravel-react"
  **reCAPTCHA con React**: [Cómo integrar reCAPTCHA en Laravel con React](/integrar-recaptcha-laravel-react/).
  :::

Esto ha sido todo. ¡Espero que te resulte útil!
