package traysearch.rsrc;

import java.awt.Graphics;
import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;

import javax.imageio.ImageIO;
import javax.swing.Icon;
import javax.swing.ImageIcon;

import org.json.JSONException;

import jcifs.util.Base64;

public class Resources
{
    public static final ImageIcon AppIcon, AppIconMini, HelpIcon, LavandaIcon, LavandaIconMini;

    public static final ImageIcon ConfigurationIcon, ConfigurationIconPressed, ShortcutIcon, ShortcutIconPressed;

    public static final ImageIcon NotFoundIcon, ClipboardIcon, FileDetailsIcon, EditIcon, MediaIcon, CMDIcon, GitBashIcon, InfoIcon;

    public static final ImageIcon CalculatorIcon, TextIcon;
    
    public static final ImageIcon GoogleIcon, BingIcon, WikiIcon;

    public static final ImageIcon BrowseIcon;

    static
    {
        ImageIcon icon0 = null, iconMini0 = null, helpIcon0 = null, lavandaIcon0 = null, lavandaIconMini0 = null;

        ImageIcon configurationIcon0 = null, configurationIconPressed0 = null, shortcutIcon0 = null, shortcutIconPressed0 = null;
        
        ImageIcon notFoundIcon0 = null, clipboardIcon0 = null, fileDetailsIcon0 = null, editIcon0 = null, mediaIcon0 = null, cmdIcon0 = null, gitBashIcon0 = null, infoIcon0 = null;
        
        ImageIcon calculatorIcon0 = null, textIcon0 = null;
        
        ImageIcon googleIcon0 = null, bingIcon0 = null, wikiIcon0 = null;
        
        ImageIcon browseIcon0 = null;
        
        try
        {
            icon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("TraySearchIcon.png"))); //$NON-NLS-1$
                    
            iconMini0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("TraySearchIconMini.png"))); //$NON-NLS-1$
            
            helpIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("Help.png"))); //$NON-NLS-1$

            lavandaIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("Lavanda.png"))); //$NON-NLS-1$
            
            lavandaIconMini0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("LavandaMini.png"))); //$NON-NLS-1$

            configurationIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("ConfigurationIcon.png"))); //$NON-NLS-1$
            
            configurationIconPressed0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("ConfigurationIconPressed.png"))); //$NON-NLS-1$

            shortcutIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("Shortcut.png")));

            shortcutIconPressed0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("ShortcutPressed.png")));
            
            calculatorIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("CalculatorIcon.png")));

            textIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("TextIcon.png")));

            notFoundIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("FileNotFound.gif")));

            clipboardIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("Clipboard.png")));
            
            fileDetailsIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("Info.png")));
            
            editIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("EditFile.png")));
            
            mediaIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("MediaFile.png")));
            
            cmdIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("CMD.png")));
            
            gitBashIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("GitBash.png")));
            
            infoIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("Info.png")));
            
            googleIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("Google.png")));
            
            bingIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("Bing.png")));
            
            wikiIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("Wiki.png")));
            
            browseIcon0 = new ImageIcon(ImageIO.read(Resources.class.getResourceAsStream("Browse.png")));
        }
        catch(IOException | IllegalArgumentException e)
        {
            e.printStackTrace(System.err);
            
            System.exit(-1);
        }
        finally
        {
            AppIcon = icon0;
            
            AppIconMini = iconMini0;
            
            HelpIcon = helpIcon0;
            
            LavandaIcon = lavandaIcon0;
            
            LavandaIconMini = lavandaIconMini0;

            ConfigurationIcon = configurationIcon0;
            
            ConfigurationIconPressed = configurationIconPressed0;
            
            ShortcutIcon = shortcutIcon0;
            
            ShortcutIconPressed = shortcutIconPressed0;

            NotFoundIcon = notFoundIcon0;
            
            ClipboardIcon = clipboardIcon0;
            
            FileDetailsIcon = fileDetailsIcon0;
            
            EditIcon = editIcon0;
            
            MediaIcon = mediaIcon0;
            
            CMDIcon = cmdIcon0;
            
            GitBashIcon = gitBashIcon0;
            
            InfoIcon = infoIcon0;
            
            CalculatorIcon = calculatorIcon0;
            
            TextIcon = textIcon0;
            
            GoogleIcon = googleIcon0;
            
            BingIcon = bingIcon0;
            
            WikiIcon = wikiIcon0;
            
            BrowseIcon = browseIcon0;
        }
    }

    public static Icon deserializeIcon(String jsonObject) throws JSONException
    {
        try
        {
            return new ImageIcon(ImageIO.read(new ByteArrayInputStream(Base64.decode(jsonObject))));
        }
        catch(IOException e)
        {
            throw new JSONException(e);
        }    
    }

    public static String serializeIcon(Icon icon) throws JSONException
    {
        try
        {
            BufferedImage image = new BufferedImage(icon.getIconWidth(), icon.getIconHeight(), BufferedImage.TYPE_INT_ARGB);
            
            Graphics g = image.createGraphics();
            icon.paintIcon(null, g, 0, 0);
            g.dispose();
            
            ByteArrayOutputStream baos = new ByteArrayOutputStream();
            
            ImageIO.write(image, "png", baos);
            
            return Base64.encode(baos.toByteArray());
        }
        catch(IOException e)
        {
            throw new JSONException(e);
        }    
    }

}
