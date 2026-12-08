<script lang="ts">
  import { Button, Field, Select } from "$press/svelte";
  import type { Edition, PenNameProfile } from "./types";
  import { optionalText } from "./model";
  import PenNameDialog from "./PenNameDialog.svelte";

  let {
    edition,
    profiles,
    projectTitle,
    onChange,
    onProfilesChanged,
    onError,
  }: {
    edition: Edition;
    profiles: PenNameProfile[];
    projectTitle: string;
    onChange: (patch: Partial<Edition>) => void;
    onProfilesChanged: (profiles: PenNameProfile[], selectId?: string | null) => void;
    onError: (message: string) => void;
  } = $props();

  let dialogOpen = $state(false);
  let editing = $state<PenNameProfile | null>(null);

  const profileOptions = $derived([
    { value: "", label: "No pen-name profile" },
    ...profiles.map((p) => ({
      value: p.id,
      label: p.imprint ? `${p.pen_name} (${p.imprint})` : p.pen_name,
    })),
  ]);
  const current = $derived(profiles.find((p) => p.id === edition.pen_name_profile_id) ?? null);

  function text(key: "title" | "subtitle" | "series_name" | "series_number" | "isbn") {
    return (value: string) => onChange({ [key]: optionalText(value) });
  }

  function openDialog(profile: PenNameProfile | null) {
    editing = profile;
    dialogOpen = true;
  }
</script>

<div class="pw-group">
  <Select
    label="Pen-name profile"
    value={edition.pen_name_profile_id ?? ""}
    options={profileOptions}
    helper="Fills the author line, copyright page, Also by list and author bio."
    onChange={(value) => onChange({ pen_name_profile_id: value || null })}
  />
  <div class="pw-row">
    {#if current}
      <Button variant="secondary" onclick={() => openDialog(current)}>Edit profile</Button>
    {/if}
    <Button variant="ghost" onclick={() => openDialog(null)}>New profile</Button>
  </div>
</div>

<div class="pw-group">
  <h4 class="pw-label">Title and series</h4>
  <Field
    label="Title"
    value={edition.title ?? ""}
    placeholder={projectTitle}
    helper="Leave empty to use the project name."
    onChange={text("title")}
  />
  <Field label="Subtitle" value={edition.subtitle ?? ""} onChange={text("subtitle")} />
  <div class="pw-pair">
    <Field label="Series" value={edition.series_name ?? ""} onChange={text("series_name")} />
    <Field
      label="Number in series"
      value={edition.series_number ?? ""}
      onChange={text("series_number")}
    />
  </div>
</div>

<div class="pw-group">
  <Field
    label="ISBN"
    value={edition.isbn ?? ""}
    helper="Each edition needs its own ISBN. It goes on the copyright page."
    onChange={text("isbn")}
  />
</div>

{#if dialogOpen}
  <PenNameDialog
    profile={editing}
    onClose={() => (dialogOpen = false)}
    onSaved={(saved, all) => {
      dialogOpen = false;
      onProfilesChanged(all, saved.id);
    }}
    onDeleted={(all) => {
      dialogOpen = false;
      onProfilesChanged(all, null);
    }}
    {onError}
  />
{/if}
