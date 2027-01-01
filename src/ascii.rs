use crate::term::ansi::Palette;

pub fn santa(palette: &Palette) -> String {
    let Palette {
        red, green, reset, ..
    } = palette;

    format!(
        r"{red}      ,--.     {reset}
    ()   {red} \    {reset}
{red}     /     \   {reset}
{red}   _/_______\  {reset}
  (__________) {reset}
   /  {green}@  @{reset}  \  {reset}
  (`._,{red}(){reset}._,') {reset}
  (  `-'`-'  ) {reset}
   \        /  {reset}
    \,,,,,/    {reset}
"
    )
}
