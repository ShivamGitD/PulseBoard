<script lang="ts">
  import { router, useForm } from "@inertiajs/svelte";

  type Status = "applied" | "interview" | "offer" | "rejected";

  interface JobApplication {
    id: number;
    company: string;
    role: string;
    stack: string;
    status: Status;
    job_url: string | null;
    follow_up_due: boolean;
  }

  interface Props {
    appName: string;
    activeApplications: number;
    applications: JobApplication[];
  }

  let { appName, activeApplications, applications }: Props = $props();

  let filter = $state<"all" | "follow_up" | Status>("all");

  const stages: Status[] = ["applied", "interview", "offer", "rejected"];

  const badgeColors: Record<Status, string> = {
    applied: "bg-sky-500/10 text-sky-400 border-sky-500/20",
    interview: "bg-amber-500/10 text-amber-400 border-amber-500/20",
    offer: "bg-emerald-500/10 text-emerald-400 border-emerald-500/20",
    rejected: "bg-rose-500/10 text-rose-400 border-rose-500/20",
  };

  let followUpCount = $derived(
    applications.filter((app) => app.follow_up_due).length,
  );

  let filteredApplications = $derived(
    filter === "all"
      ? applications
      : filter === "follow_up"
        ? applications.filter((app) => app.follow_up_due)
        : applications.filter((app) => app.status === filter),
  );

  const form = useForm({
    company: "",
    role: "",
    stack: "Rust / Svelte 5",
    job_url: "",
  });

  function submit(e: SubmitEvent) {
    e.preventDefault();
    $form.post("/applications", {
      onSuccess: () => $form.reset("company", "role", "job_url"),
    });
  }

  function updateStatus(id: number, status: string) {
    router.patch(`/applications/${id}`, { status }, { preserveScroll: true });
  }

  function removeApplication(id: number) {
    router.delete(`/applications/${id}`, { preserveScroll: true });
  }
</script>

<main class="mx-auto max-w-4xl space-y-8 p-8">
  <header
    class="flex items-baseline justify-between border-b border-slate-800 pb-4"
  >
    <div>
      <h1 class="text-3xl font-bold tracking-tight">{appName}</h1>
      <p class="mt-1 text-xs text-slate-500">
        Remote Engineering Application Radar
      </p>
    </div>
    <div class="flex items-center gap-4 text-sm text-slate-400">
      {#if followUpCount > 0}
        <span>
          Follow-ups due: <span class="font-semibold text-amber-400">
            {followUpCount}
          </span>
        </span>
      {/if}
      <span>
        Total tracked: <span class="font-semibold text-emerald-400">
          {activeApplications}
        </span>
      </span>
    </div>
  </header>

  <form
    onsubmit={submit}
    class="grid gap-4 rounded-xl border border-slate-800 bg-slate-900/60 p-6 sm:grid-cols-2"
  >
    <div>
      <label
        for="company"
        class="block text-xs font-medium text-slate-400 uppercase"
      >
        Company
      </label>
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
      <label
        for="role"
        class="block text-xs font-medium text-slate-400 uppercase"
      >
        Role
      </label>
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
      <label
        for="stack"
        class="block text-xs font-medium text-slate-400 uppercase"
      >
        Tech Stack
      </label>
      <input
        id="stack"
        bind:value={$form.stack}
        class="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm focus:border-emerald-500 focus:outline-none"
      />
    </div>

    <div>
      <label
        for="job_url"
        class="block text-xs font-medium text-slate-400 uppercase"
      >
        Posting URL (Optional)
      </label>
      <input
        id="job_url"
        bind:value={$form.job_url}
        placeholder="https://..."
        class="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm focus:border-emerald-500 focus:outline-none"
      />
      {#if $form.errors.job_url}
        <p class="mt-1 text-xs text-rose-400">{$form.errors.job_url}</p>
      {/if}
    </div>

    <div class="flex justify-end sm:col-span-2">
      <button
        type="submit"
        disabled={$form.processing}
        class="rounded-lg bg-emerald-500 px-4 py-2 text-sm font-semibold text-slate-950 hover:bg-emerald-400 disabled:opacity-50"
      >
        {$form.processing ? "Saving..." : "Log Application"}
      </button>
    </div>
  </form>

  <section class="space-y-4">
    <div class="flex flex-wrap gap-2">
      {#each ["all", "follow_up", ...stages] as tab}
        <button
          type="button"
          onclick={() => (filter = tab as "all" | "follow_up" | Status)}
          class="rounded-lg px-3 py-1.5 text-xs font-medium capitalize transition {filter ===
          tab
            ? 'border border-slate-700 bg-slate-800 text-emerald-400'
            : 'text-slate-400 hover:text-slate-200'}"
        >
          {tab === "follow_up" ? `Follow-up Due (${followUpCount})` : tab}
        </button>
      {/each}
    </div>

    <div class="space-y-3">
      {#each filteredApplications as app (app.id)}
        <div
          class="flex flex-col gap-3 rounded-lg border border-slate-800 bg-slate-900/40 px-4 py-3 sm:flex-row sm:items-center sm:justify-between"
        >
          <div>
            <div class="flex flex-wrap items-center gap-2">
              <p class="font-semibold text-slate-100">
                {app.role} <span class="text-slate-400">@ {app.company}</span>
              </p>
              {#if app.job_url}
                <a
                  href={app.job_url}
                  target="_blank"
                  rel="noopener noreferrer"
                  class="text-xs text-emerald-400 hover:underline"
                >
                  ↗ Link
                </a>
              {/if}
              {#if app.follow_up_due}
                <span
                  class="rounded-full border border-amber-500/30 bg-amber-500/15 px-2.5 py-0.5 text-[11px] font-medium text-amber-300"
                >
                  Follow-up Due
                </span>
              {/if}
            </div>
            <p class="mt-0.5 text-xs text-slate-400">{app.stack}</p>
          </div>

          <div class="flex items-center gap-2">
            <select
              aria-label="Application status"
              value={app.status}
              onchange={(e) => updateStatus(app.id, e.currentTarget.value)}
              class="rounded-full border bg-slate-950 px-3 py-1 text-xs font-medium capitalize focus:outline-none {badgeColors[
                app.status
              ] ?? badgeColors.applied}"
            >
              {#each stages as stage}
                <option value={stage} class="bg-slate-900 text-slate-100">
                  {stage}
                </option>
              {/each}
            </select>

            <button
              type="button"
              onclick={() => removeApplication(app.id)}
              title="Delete application"
              class="rounded-lg border border-slate-800 px-2.5 py-1 text-xs text-slate-400 transition hover:border-rose-500/40 hover:text-rose-400"
            >
              Delete
            </button>
          </div>
        </div>
      {:else}
        <p class="py-6 text-center text-sm text-slate-500">
          {filter === "all"
            ? "No applications logged yet. Add your first target above."
            : filter === "follow_up"
              ? "No follow-ups due right now."
              : `No applications in "${filter}" stage.`}
        </p>
      {/each}
    </div>
  </section>
</main>
