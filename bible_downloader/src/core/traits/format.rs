use super::*;
pub trait TextFormat {
    fn format_to_txt(&self) -> String;
}
// pub trait GetEnglishName {
//     fn get_english_name(&self) -> String;
//     fn get_language_english_name(&self) -> String;
//     fn get_id(&self) -> String;
//     fn get_url(&self) -> String;
// }
pub trait FormatResponse: Sized + Serialize {
    // type Doot: 'static + GetEnglishName;
    type Doot: 'static;
    fn get_vec(&mut self) -> &mut Vec<Self::Doot>;
    fn what_am_i() -> &'static str;
    fn what_souce_am_i_from() -> &'static str;
    // fn resolve(&mut self, list_args: &ListArgs) -> Result<()> {
    //     let str = if list_args.list_available_languages {
    //         self.get_vec().dedup_by_key(|x| x.get_english_name());
    //         self.get_vec()
    //             .iter()
    //             .map(|x| x.get_language_english_name().clone())
    //             .collect::<Vec<_>>()
    //             .join("\n")
    //     } else {
    //         if let Some(string) = &list_args.filter_by_languages {
    //             self.get_vec().retain(|translation| {
    //                 let lang = translation.get_language_english_name().to_lowercase();
    //                 string.to_lowercase().contains(&lang)
    //             });
    //         }
    //         if list_args.keep_format {
    //             serde_json::to_string(&self).map_err(|x| anyhow!("{x}"))?
    //         } else {
    //             self.get_vec()
    //                 .iter()
    //                 .map(|x| {
    //                     let mut s = String::new();
    //                     if list_args.show_book_language {
    //                         s = format!("Language: {}", &x.get_language_english_name());
    //                     }
    //                     if list_args.show_book_id && s.is_empty() {
    //                         s = format!("id: {}", &x.get_id());
    //                     } else if list_args.show_book_id {
    //                         s = format!("{} | id: {}", s, &x.get_id());
    //                     }
    //                     if s.is_empty() {
    //                         s = format!("{}: {}", Self::what_am_i(), &x.get_english_name());
    //                     } else {
    //                         s = format!("{} | bible_name: {}", s, &x.get_english_name());
    //                     }
    //                     if list_args.show_book_url {
    //                         s = format!(
    //                             "{} | book_url: https:bible.helloao.org{}",
    //                             s,
    //                             &x.get_url()
    //                         );
    //                     }
    //                     s
    //                 })
    //                 .collect::<Vec<String>>()
    //                 .join("\n")
    //         }
    //     };
    //     list_args.print_if(&str).write_to(str)
    // }
}
