<script lang="ts">
    import { useForm } from '@inertiajs/svelte';

    interface JobApplication {
        id: number;
        company: string;
        role: string;
        stack: string;
        status: string;
        job_url: string | null;
    }

    interface Props {
        appName: string;
        activeApplications: number;
        applications: JobApplication[];
    }

    let { appName, activeApplications, applications }: Props = $props();

    const form = useForm({
        company: '',
        role: '',
        stack: 'Rust / Svelte 5',
        job_url: '',
    });

    function submit(e: SubmitEvent) {
        e.preventDefault();
        $form.post('/applications', {
            onSuccess: () => $form.reset('company', 'role', 'job_url'),
        });
    }
</script>

<main class="mx-auto max-w-4xl p-8 space-y-8">
    <header class="flex items-baseline justify-between border-b border-slate-800 pb-4">
        <h1 class="text-3xl font-bold tracking-tight">{appName}</h1>
        <p class="text-sm text-slate-400">
            Active tracked: <span class="font-semibold text-emerald-400">{activeApplications}</span>
        </p>
    </header>

    <form onsubmit={submit} class="grid gap-4 rounded-xl border border-slate-800 bg-slate-900/60 p-6 sm:grid-cols-2">
        <div>
            <label for="company" class="block text-xs font-medium uppercase text-slate-400">Company</label>
            <input
                id="company"
                bind:value={$form.company}
                placeholder="e.g. Cloudflare"
                class="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm focus:border-emerald-500 focus:outline-none"
            />
            {#if $form.errors.company}
                <p class="mt-1 text-xs text-rose-400">{$form.errors.company}</p>
            {/if}
        </div>

        <div>
            <label for="role" class="block text-xs font-medium uppercase text-slate-400">Role</label>
            <input
                id="role"
                bind:value={$form.role}
                placeholder="e.g. Remote Rust Backend Engineer"
                class="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm focus:border-emerald-500 focus:outline-none"
            />
            {#if $form.errors.role}
                <p class="mt-1 text-xs text-rose-400">{$form.errors.role}</p>
            {/if}
        </div>

        <div>
            <label for="stack" class="block text-xs font-medium uppercase text-slate-400">Tech Stack</label>
            <input
                id="stack"
                bind:value={$form.stack}
                class="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm focus:border-emerald-500 focus:outline-none"
            />
        </div>

        <div>
            <label for="job_url" class="block text-xs font-medium uppercase text-slate-400">Posting URL (Optional)</label>
            <input
                id="job_url"
                bind:value={$form.job_url}
                placeholder="https://..."
                class="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm focus:border-emerald-500 focus:outline-none"
            />
        </div>

        <div class="sm:col-span-2 flex justify-end">
            <button
                type="submit"
                disabled={$form.processing}
                class="rounded-lg bg-emerald-500 px-4 py-2 text-sm font-semibold text-slate-950 hover:bg-emerald-400 disabled:opacity-50"
            >
                {$form.processing ? 'Saving...' : 'Log Application'}
            </button>
        </div>
    </form>

    <section class="space-y-3">
        {#each applications as app (app.id)}
            <div class="flex items-center justify-between rounded-lg border border-slate-800 bg-slate-900/40 px-4 py-3">
                <div>
                    <p class="font-semibold text-slate-100">{app.role} <span class="text-slate-400">@ {app.company}</span></p>
                    <p class="text-xs text-slate-400">{app.stack}</p>
                </div>
                <span class="rounded-full bg-emerald-500/10 px-3 py-1 text-xs font-medium text-emerald-400">
                    {app.status}
                </span>
            </div>
        {:else}
            <p class="text-center text-sm text-slate-500 py-6">No applications logged yet. Add your first target above.</p>
        {/each}
    </section>
</main>
