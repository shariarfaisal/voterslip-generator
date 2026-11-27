import type { PageConfig, Project, Voter } from "../types/models";

export interface TokenDef {
  token: string;
  labelEn: string;
  labelBn: string;
  sample: string;
}

export const DYNAMIC_TOKENS: TokenDef[] = [
  { token: "{{serial}}", labelEn: "Serial No", labelBn: "ক্রমিক নং", sample: "০০১" },
  { token: "{{name}}", labelEn: "Voter Name", labelBn: "ভোটারের নাম", sample: "রহিমা আক্তার" },
  { token: "{{voter_no}}", labelEn: "Voter No", labelBn: "ভোটার নং", sample: "৩০০৫৯৮২০০০১৫" },
  { token: "{{father_name}}", labelEn: "Father / Husband", labelBn: "পিতা / স্বামী", sample: "আবুল কালাম" },
  { token: "{{mother_name}}", labelEn: "Mother Name", labelBn: "মাতা", sample: "নুর বানু" },
  { token: "{{occupation}}", labelEn: "Occupation", labelBn: "পেশা", sample: "গৃহিনী" },
  { token: "{{dob}}", labelEn: "Date of Birth", labelBn: "জন্ম তারিখ", sample: "০৩/০৫/১৯৬৮" },
  { token: "{{address}}", labelEn: "Address", labelBn: "ঠিকানা", sample: "পাটোয়ারী বাড়ী, উত্তর চর চান্দিয়া, সোনাগাজী, ফেনী" },
  { token: "{{center_name}}", labelEn: "Polling Center", labelBn: "কেন্দ্রের নাম", sample: "উত্তর চর চান্দিয়া সরকারি প্রাথমিক বিদ্যালয়" },
  { token: "{{ward}}", labelEn: "Ward / Union", labelBn: "ওয়ার্ড", sample: "ওয়ার্ড নং-০২" },
  { token: "{{voter_area}}", labelEn: "Voter Area", labelBn: "ভোটার এলাকা", sample: "উত্তর চর চান্দিয়া" },
  { token: "{{serial_range}}", labelEn: "Serial Range", labelBn: "ক্রমিক রেঞ্জ", sample: "০০১-৭৭৫" },
  { token: "{{district}}", labelEn: "District", labelBn: "জেলা", sample: "ফেনী" },
  { token: "{{upazila}}", labelEn: "Upazila", labelBn: "উপজেলা", sample: "সোনাগাজী" },
  { token: "{{publish_date}}", labelEn: "Date", labelBn: "তারিখ", sample: "১/১০/২০২৩" },
];

export function resolveTokens(
  raw: string | null | undefined,
  voter?: Voter | null,
  project?: Project | null
): string {
  if (!raw) return "";
  const m = project?.meta;
  const map: Record<string, string> = {
    "{{serial}}": voter?.serial_no || "০০১",
    "{{name}}": voter?.name || "রহিমা আক্তার",
    "{{voter_no}}": voter?.voter_no || "৩০০৫৯৮২০০০১৫",
    "{{father_name}}": voter?.father_name || "আবুল কালাম",
    "{{mother_name}}": voter?.mother_name || "নুর বানু",
    "{{occupation}}": voter?.occupation || "গৃহিনী",
    "{{dob}}": voter?.dob || "০৩/০৫/১৯৬৮",
    "{{address}}": voter?.address || "পাটোয়ারী বাড়ী, সোনাগাজী, ফেনী",
    "{{district}}": m?.district || "ফেনী",
    "{{upazila}}": m?.upazila || "সোনাগাজী",
    "{{ward}}": m?.union_ward || "০২",
    "{{voter_area}}": m?.voter_area || "উত্তর চর চান্দিয়া",
    "{{voter_area_code}}": m?.voter_area_code || "০৫৯৮",
    "{{center_name}}": m?.center_name || "ভোট কেন্দ্রের নাম লিখুন",
    "{{serial_range}}": m?.serial_range || "০০১-৭৭৫",
    "{{publish_date}}": m?.publish_date || "২০/০১/২০২৬",
  };
  let out = raw;
  for (const [k, v] of Object.entries(map)) {
    out = out.split(k).join(v);
  }
  return out;
}

export function computeSlipDimensions(pc: PageConfig): { slipW: number; slipH: number } {
  const cols = Math.max(1, pc.columns);
  const rows = Math.max(1, pc.rows);
  const availW = pc.page_width_mm - pc.margin_left_mm - pc.margin_right_mm - (cols - 1) * pc.gap_x_mm;
  const availH = pc.page_height_mm - pc.margin_top_mm - pc.margin_bottom_mm - (rows - 1) * pc.gap_y_mm;
  return {
    slipW: Math.max(20, Number((availW / cols).toFixed(2))),
    slipH: Math.max(20, Number((availH / rows).toFixed(2))),
  };
}
